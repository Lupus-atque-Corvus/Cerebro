"""Sturz, Öse, Schrauben, Rasten und Dichtung überschlägig rechnen. Aufruf: python festigkeit.py [FALLHÖHE in m]

Sturz: Schalen, Träger als Voxel-FE (Würfel mit inkompatiblen Moden), linear elastisch. Die ganze Fallenergie geht in die
Verformung des Gehäuses, der Boden ist starr. Beides ist ungünstig. Günstig ist: Schalen und Träger gelten als verklebt.
Das ersetzt keinen Fallversuch.
"""
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
import scipy.sparse as sp
import vtk
from scipy import ndimage
from vtk.util.numpy_support import vtk_to_numpy

import gehaeuse as g

E, NU, RM = 1700.0, 0.38, 48.0                # MJF PA12: MPa, -, MPa (HP-Datenblatt; Querdehnung angenommen)
RHO, INNEN = 1.01e-6, 48e-3                   # kg/mm³; Einbauten in kg, siehe pruefen.MASSE_INNEN
VOXEL = 0.6
GLAS = dict(b=36.7, t=1.2, rho=2.5e-6, grenze=50.0)   # Display: Breite, Dicke, kg/mm³, MPa (Annahme für kurze Stöße)


def element(h):
    """Steifigkeit und Spannungsmatrix in der Mitte eines Würfels, 9 innere Moden herauskondensiert."""
    c = E / ((1 + NU) * (1 - 2 * NU))
    d = np.zeros((6, 6))
    d[:3, :3] = c * NU
    d[range(3), range(3)] = c * (1 - NU)
    d[range(3, 6), range(3, 6)] = E / (2 * (1 + NU))
    ecken = np.array([[x, y, z] for z in (-1, 1) for y in (-1, 1) for x in (-1, 1)], float)

    def bmat(p):
        dn = np.array([[e[i] / 8 * np.prod([1 + e[j] * p[j] for j in range(3) if j != i]) for i in range(3)] for e in ecken])
        dn = np.vstack([dn, np.diag(-2 * np.array(p))]) * 2 / h
        b = np.zeros((6, 33))
        for a, (x, y, z) in enumerate(dn):
            b[:, 3 * a:3 * a + 3] = [[x, 0, 0], [0, y, 0], [0, 0, z], [y, x, 0], [0, z, y], [z, 0, x]]
        return b

    q = 1 / 3 ** 0.5
    k = sum(b.T @ d @ b for b in (bmat((x, y, z)) for x in (-q, q) for y in (-q, q) for z in (-q, q))) * (h / 2) ** 3
    t = np.vstack([np.eye(24), -np.linalg.solve(k[24:, 24:], k[24:, :24])])
    # Spannung an den acht Integrationspunkten, damit Biegung in dünnen Wänden sichtbar bleibt
    s = np.stack([d @ bmat((x, y, z)) @ t for x in (-q, q) for y in (-q, q) for z in (-q, q)])
    return t.T @ k @ t, s


def fuellen(teile, h, lo, n):
    """Welche Voxelmitten liegen in einem der Körper?"""
    voll = np.zeros(n[::-1], bool)
    for s in teile:
        ecken, dreiecke = s.val().tessellate(0.05, 0.3)
        pd, pu, ze = vtk.vtkPolyData(), vtk.vtkPoints(), vtk.vtkCellArray()
        for p in ecken:
            pu.InsertNextPoint(p.toTuple())
        for t in dreiecke:
            ze.InsertNextCell(3, t)
        pd.SetPoints(pu)
        pd.SetPolys(ze)
        st = vtk.vtkPolyDataToImageStencil()
        st.SetInputData(pd)
        st.SetOutputOrigin(*(lo + h / 2))
        st.SetOutputSpacing(h, h, h)
        st.SetOutputWholeExtent(0, n[0] - 1, 0, n[1] - 1, 0, n[2] - 1)
        bild = vtk.vtkImageStencilToImage()
        bild.SetInputConnection(st.GetOutputPort())
        bild.SetInsideValue(1)
        bild.SetOutsideValue(0)
        bild.SetOutputScalarTypeToUnsignedChar()
        bild.Update()
        voll |= vtk_to_numpy(bild.GetOutput().GetPointData().GetScalars()).reshape(n[::-1]) > 0
    return voll


def netz(voll):
    z, y, x = np.nonzero(voll)
    n = np.array(voll.shape[::-1]) + 1
    knoten = np.stack([(x + i) + n[0] * ((y + j) + n[1] * (z + k)) for k in (0, 1) for j in (0, 1) for i in (0, 1)], 1)
    nr, con = np.unique(knoten, return_inverse=True)
    con = con.reshape(-1, 8)
    return np.stack([nr % n[0], nr // n[0] % n[1], nr // (n[0] * n[1])], 1).astype(float), con


def loesen(xyz, con, ke, f, fest):
    """CG, vorkonditioniert mit einem Zweigitter-Schritt (geglättete Starrkörpermoden); fest: Maske der gehaltenen Freiheitsgrade."""
    dof = (3 * con[:, :, None] + np.arange(3)).reshape(-1, 24)
    m = 3 * len(xyz)
    k = sp.coo_matrix((np.tile(ke.ravel(), len(con)), (np.repeat(dof, 24, 1).ravel(), np.tile(dof, (1, 24)).ravel())), (m, m)).tocsr()
    frei = ~fest
    k = k[frei][:, frei]
    b, d = f[frei], 1 / k.diagonal()
    # Grober Raum: je Block aus 6³ Voxeln drei Verschiebungen und drei Drehungen
    _, block = np.unique(xyz.astype(int) // 6 @ np.array([1, 1000, 1000000]), return_inverse=True)
    n, zahl = len(xyz), block.max() + 1
    c = xyz - (np.stack([np.bincount(block, xyz[:, i]) for i in range(3)], 1) / np.bincount(block)[:, None])[block]
    o, e = np.zeros(n), np.ones(n)
    moden = np.stack([np.stack(q, 1) for q in ((e, o, o), (o, e, o), (o, o, e), (o, -c[:, 2], c[:, 1]), (c[:, 2], o, -c[:, 0]), (-c[:, 1], c[:, 0], o))], 2)
    p0 = sp.coo_matrix((moden.ravel(), (np.repeat(np.arange(3 * n), 6), (6 * block[:, None, None] + np.arange(6) + np.zeros((1, 3, 1), int)).ravel())),
                       (3 * n, 6 * zahl)).tocsr()[frei]
    v = np.random.default_rng(0).random(len(b))
    for _ in range(15):                                   # größter Eigenwert von D⁻¹K für die Dämpfung
        v = d * (k @ v)
        gross = np.linalg.norm(v)
        v /= gross
    w = 4 / 3 / (1.05 * gross) * d
    p0 = (p0 - sp.diags(w) @ (k @ p0)).tocsr()
    grob = (p0.T @ (k @ p0)).toarray()
    grob[np.diag_indices_from(grob)] += 1e-9 * grob.trace() / len(grob)
    inv, pt = np.linalg.inv(grob), p0.T.tocsr()

    def vor(r):
        s = w * r
        s += w * (r - k @ s)
        s += p0 @ (inv @ (pt @ (r - k @ s)))
        s += w * (r - k @ s)
        return s + w * (r - k @ s)

    x, r = np.zeros_like(b), b.copy()
    z = vor(r)
    p, rz = z.copy(), r @ z
    for _ in range(3000):
        q = k @ p
        a = rz / (p @ q)
        x += a * p
        r -= a * q
        if np.linalg.norm(r) < 1e-2 * np.linalg.norm(b):
            break
        z = vor(r)
        rz, alt = r @ z, rz
        p = z + rz / alt * p
    else:
        raise RuntimeError("CG nicht konvergiert")
    u = np.zeros(m)
    u[frei] = x
    return u, dof


def mises(s):
    a = (s[..., 0] - s[..., 1]) ** 2 + (s[..., 1] - s[..., 2]) ** 2 + (s[..., 2] - s[..., 0]) ** 2
    return np.sqrt(a / 2 + 3 * (s[..., 3:] ** 2).sum(-1))


def selbsttest():
    """Kragbalken 24 x 3 x 1,2 mm gegen die Balkenformel."""
    h, voll = 0.6, np.ones((2, 5, 40), bool)
    xyz, con = netz(voll)
    ke, _ = element(h)
    f = np.zeros(3 * len(xyz))
    ende = np.nonzero(xyz[:, 0] == 40)[0]
    f[3 * ende + 2] = 1 / len(ende)
    u, _ = loesen(xyz, con, ke, f, np.repeat(xyz[:, 0] == 0, 3))
    soll = 24 ** 3 / (3 * E * 3 * 1.2 ** 3 / 12)
    return u[3 * ende + 2].mean() / soll


def sturz(name, richtung, xyz, con, h, masse, hoehe, lo):
    """richtung zeigt vom Gerät zum Boden. Gibt Verzögerung und Spannungen zurück."""
    ke, sm = element(h)
    r = np.array(richtung, float) / np.linalg.norm(richtung)
    tiefe = xyz @ r * h
    kontakt = tiefe > tiefe.max() - 0.9 * h
    f = np.zeros((len(xyz), 3))
    np.add.at(f, con.ravel(), np.repeat(r[None] * masse / len(con) / 8, 8 * len(con), 0))      # Trägheit je Verzögerung 1
    u, dof = loesen(xyz, con, ke, f.ravel(), np.repeat(kontakt, 3))
    a = (2 * masse * 9.81e3 * hoehe * 1e3 / (f.ravel() @ u)) ** 0.5                            # ½ f·u·a² = m·g·h, mm/s²
    v = mises(np.einsum("eq,pjq->epj", u[dof], sm)).max(1) * a
    mitte = xyz[con].mean(1)
    weg = np.linalg.norm((mitte[:, None] - xyz[kontakt][None, ::max(1, kontakt.sum() // 200)]) * h, axis=2).min(1)
    fern = weg > 5
    i = np.argmax(np.where(fern, v, 0))
    return name, a / 9810, masse * a, np.percentile(v[fern], 99), (v[fern] > RM).mean() * 100, (v > RM).mean() * 100, mitte[i] * h + lo, f.ravel() @ u * a


FAELLE = {"Ecke oben rechts": (1, -1, 0), "Ecke mit Öse": (-1, -1, 0), "Ecke unten, schräg": (1, 1, 0.6),
          "lange Kante": (1, 0, 0), "Oberkante": (0, -1, 0), "flach auf das Display": (0, 0, -1), "flach auf den Rücken": (0, 0, 1)}


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    hoehe = float(sys.argv[1]) if len(sys.argv) > 1 else 2.0
    q = selbsttest()
    print(f"Selbsttest Kragbalken: {100 * q:.0f} % der Balkenformel")
    assert 0.93 < q < 1.05
    teile = [g.frontschale(), g.deckel(), g.traeger()]
    druck = sum(s.val().Volume() for s in teile) * RHO
    masse = (druck + INNEN) * 1e-3                                                             # t, passt zu mm und MPa
    h = VOXEL
    lo = np.array([g.X0, g.Y0, g.Z0]) - 2 * h
    n = [int(np.ceil((b - a) / h)) + 4 for a, b in ((g.X0, g.X1 + g.REC_RAND), (g.Y0, g.Y1), (g.Z0, g.Z1))]
    voll = fuellen(teile, h, lo, n)
    marken, zahl = ndimage.label(voll)
    voll = marken == 1 + np.argmax(np.bincount(marken.ravel())[1:])
    xyz, con = netz(voll)
    print(f"Masse {masse * 1e6:.0f} g, Fallenergie {masse * 9810 * hoehe * 1e3 / 1000:.2f} J, Aufprall {(2 * 9.81 * hoehe) ** 0.5:.1f} m/s, "
          f"{len(con)} Elemente, Volumen {len(con) * h ** 3 / 1000:.1f} statt {druck / RHO / 1000:.1f} cm³")
    print(f"\nSturz aus {hoehe} m             g     Kraft N   99 % MPa   über {RM:.0f} MPa abseits / gesamt   höchste Stelle   Glas MPa")
    with ProcessPoolExecutor(3) as p:
        for r in [x.result() for x in [p.submit(sturz, k, v, xyz, con, h, masse, hoehe, lo) for k, v in FAELLE.items()]]:
            flach = "flach" in r[0]
            glas = 0.75 * GLAS["rho"] * 1e-3 * GLAS["t"] * r[1] * 9810 * (GLAS["b"] / GLAS["t"]) ** 2 if flach else 0
            print(f"{r[0]:24s}{r[1]:7.0f}{r[2]:9.0f}{r[3]:10.0f}{r[4]:12.2f} % / {r[5]:.2f} %        ({r[6][0]:.0f}, {r[6][1]:.0f}, {r[6][2]:.0f})"
                  + (f"     {glas:.0f}" if flach else ""))

    print("\nÖse, Zug 100 N an der Kordel, nur der dünne Steg gerechnet")
    steg = g.OESE_R - g.OESE_D / 2 - g.R_ECKE * (2 ** 0.5 - 1)
    laenge = 4.0
    print(f"  Steg {steg:.2f} mm dick: Biegung {100 * g.OESE_D / 8 / (laenge * steg ** 2 / 6):.0f} MPa von {RM:.0f}")
    print("Schraube M2 x 8 in PA12: Ausreißen " f"{3.14 * 1.8 * 4.5 * 0.5 * RM * 0.577:.0f} N je Schraube (halbe Gewindefläche)")
    print(f"Rasten: Überdeckung 0,3 mm, Seitenwand federt auf {g.NAHT - g.ZI0:.1f} mm Höhe, Dehnung "
          f"{100 * 1.5 * 1.85 * 0.3 / (g.NAHT - g.ZI0) ** 2:.1f} % (dauerhaft bis rund 3 %)")
    lang = 2 * (g.X1 - g.X0 + g.Y1 - g.Y0 - 4 * g.NUT_AUSSEN)
    print(f"Dichtung: {lang:.0f} mm, bei weichem Schaum mit 20 kPa rund {lang * g.DICHT_B * 0.02:.0f} N Anpresskraft, verteilt auf 2 Schrauben, 6 Rasten, 2 Zungen")


if __name__ == "__main__":
    main()
