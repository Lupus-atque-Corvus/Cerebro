"""Prüft Gehäuse und Dock aus gehaeuse.py gegen die echten Platinen. Exit-Code 1 bei jeder Verletzung.

Aufruf: python pruefen.py [NAME=WERT ...]
NAME=WERT ändert ein Maß aus gehaeuse.py nur für diesen Lauf, zum Beispiel TASTER_HUB=0.9 oder ZELLE_Y=44.
So lässt sich zeigen, dass die Prüfung einen Fehler findet.
"""

import sys
import time
from concurrent.futures import ProcessPoolExecutor

import cadquery as cq
import vtk

import bauraum as br
import gehaeuse as g

WAND_MIN = {"frontschale": 0.6, "dockschale": 0.6}   # Lippe unter der verklebten Scheibe, Haut über den Magneten; sonst 0,7
DICHTE = {"druck": 1.0e-3, "stahl": 7.85e-3}  # g/mm³
MASSE_INNEN = 48.0                           # [A] Zelle 18, Display 8, Platinen und Kleinteile 22 g

fehler = []


def melde(ok, text):
    print(("ok     " if ok else "FEHLER ") + text)
    if not ok:
        fehler.append(text)


def volumen(a, b):
    """Schnittvolumen zweier Körperlisten, Hüllquader als Vorfilter."""
    v = 0.0
    for p, pb in a:
        for q, qb in b:
            if br.touches(pb, qb):
                v += sum(s.Volume() for s in p.intersect(q).Solids())
    return v


def koerper(s):
    return [(k, k.BoundingBox()) for k in s.solids().vals()]


def verschoben(teil, x=0.0, y=0.0, z=0.0):
    return [(m, m.BoundingBox()) for m in (k.moved(cq.Location(cq.Vector(x, y, z))) for k, _ in teil)]


# Gewollte Berührung oder gemeinsames Bauteil, alles andere darf sich nicht schneiden
ERLAUBT = br.ALLOWED | {frozenset(p) for p in (("fpc_buchse", "flexleitung"), ("esp32", "platine"))}


def kollisionen(teile, titel, erlaubt=ERLAUBT):
    namen, n = sorted(teile), 0
    for i, a in enumerate(namen):
        for b in namen[i + 1:]:
            if frozenset((a, b)) in erlaubt:
                continue
            n += 1
            v = volumen(teile[a], teile[b])
            if v > 0.01:
                melde(False, f"{titel}: {a} / {b} durchdringen sich, {v:.2f} mm³")
    print(f"       {titel}: {len(namen)} Teile, {n} Paare geprüft")


def wandstaerke(name, s, grenze):
    """Von jedem Dreieck der Oberfläche nach innen messen, bis zur nächsten parallelen Wand."""
    roh = s.val().toVtkPolyData(0.05, 0.3, False)
    pd = vtk.vtkPolyData()                                # nur die Dreiecke, ohne Kanten und Ecken
    pd.SetPoints(roh.GetPoints())
    pd.SetPolys(roh.GetPolys())
    nrm = vtk.vtkPolyDataNormals()
    nrm.SetInputData(pd)
    nrm.ComputeCellNormalsOn()
    nrm.ComputePointNormalsOff()
    nrm.ConsistencyOn()
    nrm.AutoOrientNormalsOn()
    nrm.SplittingOff()
    nrm.Update()
    pd = nrm.GetOutput()
    n = pd.GetCellData().GetNormals()
    baum = vtk.vtkStaticCellLocator()
    baum.SetDataSet(pd)
    baum.BuildLocator()
    t, x, pc = vtk.mutable(0.0), [0.0] * 3, [0.0] * 3
    sub, cid = vtk.mutable(0), vtk.mutable(0)
    kleinst, stellen = 99.0, {}                           # Stellen im 5-mm-Raster: [Fläche, Dicke, Punkt]
    for i in range(pd.GetNumberOfCells()):
        c = pd.GetCell(i)
        p = [c.GetPoints().GetPoint(k) for k in range(3)]
        m = [sum(q[k] for q in p) / 3 for k in range(3)]
        d = n.GetTuple3(i)
        if not baum.IntersectWithLine([m[k] - 0.003 * d[k] for k in range(3)], [m[k] - 3 * d[k] for k in range(3)],
                                      1e-6, t, x, pc, sub, cid):
            continue
        e = n.GetTuple3(cid.get())
        if sum(d[k] * e[k] for k in range(3)) > -0.95:       # Kante oder Rundung, keine Wand
            continue
        w = float(t.get()) * 2.997 + 0.003
        kleinst = min(kleinst, w)
        if w < grenze - 0.01:
            a = stellen.setdefault(tuple(round(q / 5) for q in m), [0.0, w, m])
            a[0] += c.ComputeArea()
            if w < a[1]:
                a[1:] = w, m
    # Flecken bis 0,8 mm² sind Stege der Gravur oder Kantenreste
    schlimm = sorted((a for a in stellen.values() if a[0] > 0.8), key=lambda a: -a[0])
    melde(not schlimm, f"Wandstärke {name}: kleinste {kleinst:.2f} mm, mindestens {grenze}" + "".join(
        f"\n         {a:.1f} mm² mit {w:.2f} mm um ({m[0]:.1f}, {m[1]:.1f}, {m[2]:.1f})" for a, w, m in schlimm[:12]))


def abstand(a, b, bis=99.0):
    """Kleinster Abstand. Nur Flächenpaare, deren Hüllquader näher als bis liegen (sonst rechnet OCC minutenlang)."""
    def flaechen(t):
        for k, _ in t:
            for f in k.Faces():
                q = f.BoundingBox()
                yield f, (q.xmin, q.ymin, q.zmin), (q.xmax, q.ymax, q.zmax)

    fb, d = list(flaechen(b)), bis
    for f, lo, hi in flaechen(a):
        for h, lo2, hi2 in fb:
            if sum(max(lo2[i] - hi[i], lo[i] - hi2[i], 0.0) ** 2 for i in range(3)) < d * d:
                d = min(d, f.distance(h))
    return d


def bauen(auftrag):
    """Ein Teil in einem eigenen Prozess bauen. Die Änderungen der Kommandozeile gelten auch dort."""
    name, aenderungen = auftrag
    for k, v in aenderungen.items():
        setattr(g, k, v)
    if name in g.TASTEN:
        return g.taste(name).val()
    return getattr(g, name)().val()


def geraet_pruefen(druck, einbau):
    alle = {**druck, **einbau}
    kollisionen(alle, "Gerät")

    h = (g.X1 - g.X0, g.Y1 - g.Y0, g.Z1 - g.Z0)
    melde(h[0] <= 41.35 and h[1] <= 93.0 and h[2] <= 14.45, "Außenmaß {:.2f} x {:.2f} x {:.2f} mm (Ziel 41,3 x 92,7 x 14,4)".format(*h))

    # Tasten: Hub, Rückhaltung, Spiel
    luft = g.MEMBRAN_X - g.STOESSEL_X
    melde(0 <= luft <= 0.1, f"Leerweg zwischen Membran und Stößel {luft:.2f} mm (0 bis 0,1)")
    stoessel = {k for k, (_, b) in enumerate(alle["zusatzplatine"]) if b.xmax > g.STOESSEL_X - 0.01}
    ohne = [q for i, q in enumerate(alle["zusatzplatine"]) if i not in stoessel]
    melde(len(stoessel) == 3, f"{len(stoessel)} von 3 Stößeln enden im STEP bei x = {g.STOESSEL_X}")
    for n in g.TASTEN:
        k = alle["taste_" + n]
        weg = g.TASTER_HUB + luft + 0.15
        v = sum(volumen(verschoben(k, x=-weg), t) for t in (alle["frontschale"], alle["traeger"], ohne))
        melde(v < 0.01 and weg <= g.MEMBRAN_X - g.br.INNER_X[1], f"Taste {n}: Weg {weg:.2f} mm frei (Hub {g.TASTER_HUB} + Leerweg + 0,15 Reserve)")
        melde(volumen(verschoben(k, x=0.3), alle["frontschale"]) > 0.5, f"Taste {n}: Bund hält die Kappe im Gehäuse")
    ueber = g.X1 + g.REC_RAND - max(b.xmax for _, b in alle["taste_rec"])
    melde(0.15 <= ueber, f"REC liegt {ueber:.2f} mm unter dem Schutzrand")

    # Schieber
    tief = g.HEBEL_Y - g.Y0
    melde(0.5 <= tief <= 1.0, f"Schieber {tief:.2f} mm versenkt (0,5 bis 1)")
    aus = koerper(g.schieberkappe(aus=True))
    v = volumen(aus, alle["frontschale"]) + volumen(aus, alle["rueckdeckel"])
    melde(v < 0.01, "Schieberkappe: Stellung AUS frei")

    # Fügespiele
    for a, b, soll in (("rueckdeckel", "zusatzplatine", 0.04), ("traeger", "zusatzplatine", 0.0),
                       ("display", "frontschale", 0.19), ("akku", "frontschale", 0.15), ("akku", "traeger", 0.15),
                       ("akku", "fussplatine", 0.15), ("akku", "zusatzplatine", 0.15), ("taste_hoch", "frontschale", 0.04),
                       ("platine", "frontschale", 0.25), ("motor", "akku", 0.5), ("motor", "zusatzplatine", 0.25),
                       ("schieberkappe", "frontschale", 0.04), ("magnet_1", "fussplatine", 0.1)):
        d = abstand(alle[a], alle[b], soll + 0.2)
        melde(d >= soll, f"Abstand {a} / {b}: {'über ' if d == soll + 0.2 else ''}{d:.2f} mm (mindestens {soll})")

    # Akku: Quellen und Abstand zum Display
    frei = g.ZELLE_Z1 - g.ZELLE[2] - br.PANEL_Z1
    melde(frei >= g.ZELLE[2] * (g.QUELLEN - 1) + 0.2, f"Zelle hat nach vorn {frei:.2f} mm Luft, zum Quellen nötig "
                                                      f"{g.ZELLE[2] * (g.QUELLEN - 1):.2f} + 0,2")

    # Flexleitung und Fenster
    melde(g.FLEX_R - g.FLEX_T >= 1.0, f"Flexleitung: Innenradius {g.FLEX_R - g.FLEX_T:.1f} mm (mindestens 1,0 [A], Datenblatt nennt keinen Wert)")
    w = [b for _, b in koerper(g.fenster(0, 0, 1, 0.1))][0]
    melde(abs(w.xlen - 29.056) < 0.01 and abs(w.ylen - 66.896) < 0.01 and 0.2 <= g.FENSTER_LUFT <= 0.8,
          f"Fenster {w.xlen + 2 * g.FENSTER_LUFT:.1f} x {w.ylen + 2 * g.FENSTER_LUFT:.1f} mm um die aktive Fläche {w.xlen:.2f} x {w.ylen:.2f}")

    # Antenne und Magnete
    for n, soll in (("akku", 4), ("deckelschraube", 4), ("platinenschraube_0", 4), ("platinenschraube_1", 4), ("fussplatine", 4),
                    ("motor", 10), ("magnet_0", 10), ("magnet_1", 10), ("lautsprecher", 10)):
        d = abstand(alle[n], alle["antenne"])
        melde(d >= soll, f"Antenne / {n}: {d:.1f} mm (mindestens {soll})")
    for n in ("motor", "lautsprecher"):
        d = min(abstand(alle[n], alle[f"magnet_{i}"]) for i in (0, 1))
        melde(d >= 14.8, f"Magnet / {n}: {d:.1f} mm (Soll 15)")


def dock_pruefen(druck, einbau, dock, dock_einbau):
    unten = g.box(-20, 60, 55, 100, -20, 20)
    rein = {n: koerper(g.ins_dock(cq.Workplane(obj=s.val()).intersect(unten))) for n, s in druck.items() if n in ("frontschale", "rueckdeckel")}
    platte = dock_einbau["dockplatine"]
    stifte = [q for q in platte if q[1].zlen > 6 and q[1].xlen < 2]
    kontakte = [q for q in koerper(g.ins_dock(einbau["fussplatine"])) if q[1].xlen < 4]
    teile = {**dock, **dock_einbau, **rein, "geraet_deckelschraube": koerper(g.ins_dock(einbau["deckelschraube"])),
             "geraet_kontakte": kontakte}
    kollisionen({**teile, "dockplatine": [q for q in platte if q not in stifte]}, "Dock mit Gerät", set())
    melde(len(stifte) == 3 and volumen(stifte, dock["dockschale"]) < 0.01, "Federstifte gehen frei durch die Auflage")

    # Federstifte: Hub und Lage
    hub = g.STIFT_Z - g.AUFLAGE
    melde(abs(hub - g.STIFT_FREI) <= 0.15 and hub < g.STIFT_HUB - 0.3, f"Federstifte federn {hub:.2f} mm ein (Soll {g.STIFT_FREI}, Anschlag {g.STIFT_HUB})")
    for k, (st, ko) in enumerate(zip(sorted(stifte, key=lambda q: q[1].xmin), sorted(kontakte, key=lambda q: q[1].xmin))):
        v = volumen([st], [ko]) / (3.1416 * 0.53 ** 2)
        a, b = st[1].center, ko[1].center
        melde(abs(a.x - b.x) < 0.3 and 0.3 < v < 0.8, f"Stift {k}: trifft den Kontakt, seitlich {abs(a.x - b.x):.2f} mm daneben, taucht {v:.2f} mm ein")

    # Magnete
    m = [g.ins_dock(einbau[f"magnet_{i}"]).val().distance(dock_einbau[f"dockmagnet_{i}"][0][0]) for i in (0, 1)]
    melde(max(m) <= 1.6, f"Magnetpaare: Abstand {m[0]:.2f} und {m[1]:.2f} mm (höchstens 1,6)")

    # Einlegen: gerade von oben, richtig herum frei, sonst schon weit über den Stiften blockiert
    hoch = g.ins_dock(cq.Workplane(obj=cq.Edge.makeLine(cq.Vector(0, 1, 0), cq.Vector(0, 0, 0)))).val()
    r = hoch.endPoint() - hoch.startPoint()

    x0, x1 = g.X0 - 2, g.X1 + 2                           # nur die Tasche, das spart die halbe Rechenzeit
    tasche = koerper(g.cut(cq.Workplane(obj=dock["dockschale"][0][0]), g.box(-99, x0, -99, 99, -9, 99), g.box(x1, 99, -99, 99, -9, 99), g.box(-99, 99, 17, 99, -9, 99)))

    def stoss(teil, s):
        return volumen(verschoben(teil, r.x * s, r.y * s, r.z * s), tasche)

    richtig = rein["frontschale"] + rein["rueckdeckel"]
    v = max(stoss(richtig, s) for s in (0, 0.5, 1, 2, 4, 6, 8, 10, 12, 15, 20))
    melde(v < 0.01, f"Einlegen richtig herum: frei auf dem ganzen Weg ({v:.2f} mm³)")
    mitte = cq.Vector((g.X0 + g.X1) / 2, (g.Y0 + g.Y1) / 2, (g.Z0 + g.Z1) / 2)
    for text, ax in (("Display nach hinten", (0, 1, 0)), ("auf dem Kopf", (0, 0, 1)), ("auf dem Kopf, Display nach hinten", (1, 0, 0))):
        falsch = []
        for n in ("frontschale", "rueckdeckel"):
            s = druck[n].val().rotate(mitte, mitte + cq.Vector(*ax), 180)
            falsch += koerper(g.ins_dock(cq.Workplane(obj=s).intersect(unten)))
        frei = next((s for s in range(0, 21) if stoss(falsch, s) < 1.0), 21)
        melde(frei >= 5, f"Einlegen {text}: blockiert {frei} mm über der Auflage (mindestens 5, Stifte stehen {hub:.1f} vor)")

    # Stand: 1,6 N seitlich auf HOCH
    masse = MASSE_INNEN + DICHTE["druck"] * sum(k.Volume() for s in druck.values() for k in s.solids().vals())
    md = DICHTE["druck"] * sum(k.Volume() for t in dock.values() for k, _ in t) + 9.0
    md += DICHTE["stahl"] * sum(dock_einbau[f"stahl_{i}"][0][0].Volume() for i in (0, 1))
    hebel = g.ins_dock(cq.Workplane(obj=cq.Vertex.makeVertex(0, g.TASTEN["hoch"][0], 2))).val().toTuple()[2]
    halb = g.FUSS_X + 5
    braucht = 1.6 * hebel / (halb * 9.81e-3)
    melde(masse + md >= braucht, f"Stand: Gerät {masse:.0f} g + Dock {md:.0f} g, nötig {braucht:.0f} g bei 1,6 N auf HOCH in {hebel:.0f} mm Höhe")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    t0 = time.time()
    aenderungen = {}
    for a in sys.argv[1:]:
        k, w = a.split("=")
        assert isinstance(getattr(g, k), (int, float)), f"{k} ist kein einfaches Maß in gehaeuse.py"
        aenderungen[k] = float(w)
        print(f"Geändert für diesen Lauf: {k} = {w} statt {getattr(g, k)}")
        setattr(g, k, float(w))
    bauteile = ["dockschale", "deckel", "frontschale", "traeger", "dockboden", *g.TASTEN, "schieberkappe"]
    with ProcessPoolExecutor() as pool:
        s = dict(zip(bauteile, pool.map(bauen, [(b, aenderungen) for b in bauteile])))
    s = {k: cq.Workplane(obj=v) for k, v in s.items()}
    druck = {"frontschale": s["frontschale"], "rueckdeckel": s["deckel"], "traeger": s["traeger"],
             "schieberkappe": s["schieberkappe"], **{"taste_" + n: s[n] for n in g.TASTEN}}
    dock = {n: s[n] for n in ("dockschale", "dockboden")}
    einbau = {**g.zuschnitte(), **g.innenteile()}
    print(f"       gebaut in {time.time() - t0:.0f} s")

    geraet_pruefen({k: koerper(v) for k, v in druck.items()}, {k: koerper(v) for k, v in einbau.items()})
    dock_pruefen(druck, einbau, {k: koerper(v) for k, v in dock.items()}, {k: koerper(v) for k, v in g.dockeinbau().items()})
    for n, t in {**druck, **dock}.items():
        wandstaerke(n, t, WAND_MIN.get(n, 0.7))

    print(f"\n{len(fehler)} Verletzungen, {time.time() - t0:.0f} s" + ("" if fehler else ": alles in Ordnung"))
    sys.exit(1 if fehler else 0)


if __name__ == "__main__":
    main()
