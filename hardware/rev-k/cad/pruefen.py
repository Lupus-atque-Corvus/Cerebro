"""Prüft Gehäuse und Dock aus gehaeuse.py gegen die echten Platinen. Exit-Code 1 bei jeder Verletzung.

Aufruf: python pruefen.py [NAME=WERT ...]
NAME=WERT ändert ein Maß aus gehaeuse.py nur für diesen Lauf, zum Beispiel TASTER_HUB=0.9 oder ZELLE_Y=44.
So lässt sich zeigen, dass die Prüfung einen Fehler findet.
"""

import math
import sys
import time
from collections import Counter
from concurrent.futures import ProcessPoolExecutor

import cadquery as cq
import vtk

import bauraum as br
import gehaeuse as g

# Lippe unter der verklebten Scheibe, Haut über den Magneten, Bund der Kappen, 0,25 hohe Stufe am Rand der Schieberkappe; sonst 0,7
WAND_MIN = {"frontschale": 0.6, "dockschale": 0.6, "schieberkappe": 0.4, **{"taste_" + t: 0.6 for t in g.TASTEN}}
DICHTE = {"druck": 1.0e-3, "stahl": 7.85e-3}  # g/mm³
MASSE_INNEN = 48.0                           # [A] Zelle 18, Display 8, Platinen und Kleinteile 22 g

zeilen = []                                  # Ausgabe des laufenden Prozesses


def melde(ok, text):
    zeilen.append(("ok     " if ok else "FEHLER ") + text)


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
ERLAUBT = br.ALLOWED | {frozenset(p) for p in (("fpc_buchse", "flexleitung"), ("esp32", "platine"), ("usb_c", "usb_stopfen"))}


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
    zeilen.append(f"       {titel}: {len(namen)} Teile, {n} Paare geprüft")


def wandstaerke(name, s, grenze):
    """Von jedem Dreieck der Oberfläche nach innen messen, bis zur nächsten parallelen Wand."""
    ecken, dreiecke = s.val().tessellate(0.05, 0.3)       # Umlauf kommt aus OCC, Normalen zeigen sicher nach außen
    punkte, zellen = vtk.vtkPoints(), vtk.vtkCellArray()
    for q in ecken:
        punkte.InsertNextPoint(q.toTuple())
    for d in dreiecke:
        zellen.InsertNextCell(3, d)
    pd = vtk.vtkPolyData()
    pd.SetPoints(punkte)
    pd.SetPolys(zellen)
    kreuz = [(ecken[b] - ecken[a]).cross(ecken[c] - ecken[a]) for a, b, c in dreiecke]
    netz = sum(k.dot(ecken[d[0]]) for k, d in zip(kreuz, dreiecke)) / 6
    assert abs(netz / s.val().Volume() - 1) < 0.01, f"{name}: Netz falsch orientiert, {netz:.1f} mm³"
    n = [(k / k.Length).toTuple() if k.Length > 1e-9 else None for k in kreuz]
    baum = vtk.vtkStaticCellLocator()
    baum.SetDataSet(pd)
    baum.BuildLocator()
    t, x, pc = vtk.mutable(0.0), [0.0] * 3, [0.0] * 3
    sub, cid = vtk.mutable(0), vtk.mutable(0)
    kleinst, stellen = 99.0, {}                           # Stellen im 5-mm-Raster: [Fläche, Dicke, Punkt]
    for i in range(pd.GetNumberOfCells()):
        c, d = pd.GetCell(i), n[i]
        if d is None:
            continue
        p = [c.GetPoints().GetPoint(k) for k in range(3)]
        m = [sum(q[k] for q in p) / 3 for k in range(3)]
        if not baum.IntersectWithLine([m[k] - 0.003 * d[k] for k in range(3)], [m[k] - 3 * d[k] for k in range(3)],
                                      1e-6, t, x, pc, sub, cid):
            continue
        e = n[cid.get()]
        if e is None or sum(d[k] * e[k] for k in range(3)) > -0.95:       # Kante oder Rundung, keine Wand
            continue
        w = float(t.get()) * 2.997 + 0.003
        kleinst = min(kleinst, w)
        if w < grenze - 0.01:
            a = stellen.setdefault(tuple(round(q / 5) for q in m), [0.0, w, m])
            a[0] += c.ComputeArea()
            if w < a[1]:
                a[1:] = w, m
    # Einzelne Flecken bis 1,2 mm² sind Stege der Gravur oder Kantenreste, zusammen höchstens 3 mm²
    summe = sum(a[0] for a in stellen.values())
    schlimm = sorted((a for a in stellen.values() if a[0] > 1.2 or summe > 3), key=lambda a: -a[0])
    dicke = f"kleinste {kleinst:.2f} mm" if kleinst < 3 else "überall über 3 mm oder ohne parallele Gegenwand"
    klein = f", darunter nur Flecken von zusammen {summe:.1f} mm²" if stellen and not schlimm else ""
    melde(not schlimm, f"Wandstärke {name}: {dicke}, mindestens {grenze}{klein}" + "".join(
        f"\n         {a:.1f} mm² mit {w:.2f} mm um ({m[0]:.1f}, {m[1]:.1f}, {m[2]:.1f})" for a, w, m in schlimm[:12]))


def gewinde(druck, dock):
    """Um jedes Kernloch muss auf der Schraubenlänge ringsum Material stehen."""
    def ring(x, y, z, kern, h, achse="Z"):
        return g.cut(g.cyl(x, y, z, kern + 0.55, h, achse), g.cyl(x, y, z, kern + 0.05, h, achse))

    stellen = [("Deckelschraube", druck["frontschale"], ring(*g.SCHRAUBE, g.NUT_Z - 7.9, 0.8, 5.3))]
    stellen += [(f"Platinenschraube {i}", druck["traeger"], ring(x, y, -2.9, 0.8, 1.8)) for i, (x, y) in enumerate(g.LOECHER[:2])]
    stellen += [(f"Bodenschraube {i}", dock["dockschale"], ring(x, y, 3.3, 1.25, 7)) for i, (x, y) in enumerate(g.BODEN_SCHRAUBEN)]
    stellen += [(f"Dockplatinenschraube {i}", dock["dockschale"], g.ins_dock(ring(x, g.Y1 + g.AUFLAGE - 4.2, z, 0.8, 4.1, "Y")))
                for i, (x, z) in enumerate(g.PLATTE_LOECHER)]
    for name, teil, r in stellen:
        voll = volumen(koerper(r), koerper(teil)) / r.val().Volume()
        melde(voll > 0.98, f"Gewinde {name}: {100 * voll:.0f} % ringsum Material")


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


def auftrag(funktion, args, aenderungen):
    """Läuft in einem eigenen Prozess. Die Änderungen der Kommandozeile gelten auch dort."""
    for k, v in aenderungen.items():
        setattr(g, k, v)
    zeilen.clear()
    return globals()[funktion](*args), list(zeilen)


def bauen(name):
    return g.taste(name) if name in g.TASTEN else getattr(g, name)()


def einbauteile():
    return {**g.zuschnitte(), **g.innenteile()}


def durchdringung(druck):
    kollisionen({k: koerper(v) for k, v in {**druck, **einbauteile()}.items()}, "Gerät")


def montage(druck):
    """Alles muss gerade von hinten in die Frontschale passen, danach schwenkt der Deckel samt Zelle zu."""
    t = {k: koerper(v) for k, v in {**druck, **einbauteile()}.items()}
    schon_da = [k for n in ("frontschale", "schieberkappe", "taste_hoch", "taste_runter", "taste_rec", "membran_rec",
                            "membran_hoch_runter", "magnet_0", "magnet_1") for k in t[n]]
    for n in ("display", "traeger", "platine", "usb_c", "zusatzplatine"):
        v = max(volumen(verschoben(t[n], z=s), schon_da) for s in (0.5, 1.5, 3, 5, 8))
        melde(v < 0.01, f"Montage: {n} geht gerade von hinten hinein ({v:.2f} mm³)")
    # Fußplatine: erst weiter oben einlegen, dann mit den Kontakten nach unten in die Löcher schieben
    da = schon_da + t["traeger"] + t["display"]
    v = max([volumen(verschoben(t["fussplatine"], y=-g.EINBAU_Y, z=s), da) for s in (0, 0.5, 1.5, 3, 5, 8)]
            + [volumen(verschoben(t["fussplatine"], y=-g.EINBAU_Y * s), da) for s in (0.75, 0.5, 0.25)])
    melde(v < 0.01, f"Montage: Fußplatine einlegen und nach unten schieben ({v:.2f} mm³)")
    # Motor erst nach dem Modul: an der Wand klebend stünde er dem Display im Weg
    modul = schon_da + [k for n in ("display", "traeger", "platine", "zusatzplatine") for k in t[n]]
    v = max(volumen(verschoben(t["motor"], z=s), modul) for s in (0.5, 1.5, 3, 5, 8))
    melde(v < 0.01, f"Montage: motor geht nach dem Modul gerade von hinten hinein ({v:.2f} mm³)")
    a = cq.Vector(0, g.YI0 - 0.6, 4.8)                    # Drehpunkt: Zungen in der Oberkante
    v = 0.0
    for grad in (1, 2, 3, 4.4, 6):
        for n, gegen in (("rueckdeckel", ("fussplatine", "zusatzplatine", "traeger")), ("akku", ("fussplatine", "traeger", "frontschale"))):
            s = [k.rotate(a, a + cq.Vector(1, 0, 0), grad) for k, _ in t[n]]
            v = max(v, *(volumen([(k, k.BoundingBox()) for k in s], t[m]) for m in gegen))
    melde(v < 0.01, f"Montage: Deckel mit Zelle schwenkt zu, ohne anzustoßen ({v:.2f} mm³)")


def druckbar(name, teil):
    """Pulverbett (MJF, SLS): ein geschlossener Körper, kein eingeschlossenes Pulver, STL ohne offene Kanten."""
    s = teil.solids().vals()
    huellen = sum(len(q.Shells()) for q in s)
    ecken, dreiecke = teil.val().tessellate(0.02, 0.2)
    nr = {}
    ids = [nr.setdefault((round(p.x, 4), round(p.y, 4), round(p.z, 4)), len(nr)) for p in ecken]
    kanten = Counter(tuple(sorted((ids[t[i]], ids[t[i - 1]]))) for t in dreiecke for i in range(3) if ids[t[i]] != ids[t[i - 1]])
    offen = sum(n % 2 for n in kanten.values())
    melde(len(s) == 1 and huellen == 1 and all(q.isValid() for q in s) and not offen,
          f"Druckbar {name}: {len(s)} Körper, {huellen - len(s)} Hohlräume mit eingeschlossenem Pulver, {offen} offene Kanten")


def geraet_pruefen(druck):
    alle = {k: koerper(v) for k, v in {**druck, **einbauteile()}.items()}
    h = (g.X1 - g.X0, g.Y1 - g.Y0, g.Z1 - g.Z0)
    melde(h[0] <= 42.95 and h[1] <= 95.9 and h[2] <= 15.1, "Außenmaß {:.2f} x {:.2f} x {:.2f} mm (höchstens 42,9 x 95,9 x 15,1)".format(*h))
    x0, x1, y0, y1 = br.ACTIVE
    r = (x0 - g.X0, g.X1 - x1, y0 - g.Y0, g.Y1 - y1)
    melde(abs(r[0] - r[1]) < 0.05, "Rand um die Anzeige: links {:.2f}, rechts {:.2f}, oben {:.2f}, unten {:.2f} mm".format(*r))
    for n in g.TASTEN:
        melde(abs(g.TASTEN[n][2] - g.MITTE_Z) < 0.01, f"Taste {n} sitzt in der Mitte der Gehäusedicke")
    # Dichtnut: ringsum Boden und äußere Flanke, nirgends unterbrochen
    for text, ring in (("Boden", g.dichtring(g.NAHT + g.DICHT_T + 0.02, g.NAHT + g.DICHT_T + 0.2)),
                       ("Flanke außen", g.dichtring(g.NAHT + 0.02, g.NAHT + g.DICHT_T, 0.3, g.NUT_AUSSEN - 0.32))):
        voll = volumen(koerper(ring), alle["rueckdeckel"]) / ring.val().Volume()
        melde(voll > 0.995, f"Dichtnut {text}: {100 * voll:.1f} % geschlossen")
    voll = volumen(koerper(g.dichtring(g.NAHT - 0.3, g.NAHT - 0.02)), alle["frontschale"]) / g.dichtring(g.NAHT - 0.3, g.NAHT - 0.02).val().Volume()
    melde(voll > 0.995, f"Dichtnut Gegenfläche der Frontschale: {100 * voll:.1f} % geschlossen")

    # Tasten: Hub, Rückhaltung, Spiel
    luft = g.MEMBRAN_X - g.STOESSEL_X
    melde(0.08 <= luft <= 0.15, f"Leerweg zwischen Membran und Stößel {luft:.2f} mm (0,08 bis 0,15)")
    stoessel = {k for k, (_, b) in enumerate(alle["zusatzplatine"]) if b.xmax > g.STOESSEL_X - 0.01}
    ohne = [q for i, q in enumerate(alle["zusatzplatine"]) if i not in stoessel]
    melde(len(stoessel) == 3, f"{len(stoessel)} von 3 Stößeln enden im STEP bei x = {g.STOESSEL_X}")
    for n in g.TASTEN:
        k = alle["taste_" + n]
        weg = g.TASTER_HUB + luft + 0.15
        v = sum(volumen(verschoben(k, x=-weg), t) for t in (alle["frontschale"], alle["traeger"], ohne))
        melde(v < 0.01 and weg <= g.MEMBRAN_X - g.br.INNER_X[1], f"Taste {n}: Weg {weg:.2f} mm frei (Hub {g.TASTER_HUB} + Leerweg + 0,15 Reserve)")
        melde(volumen(verschoben(k, x=0.3), alle["frontschale"]) > 0.5, f"Taste {n}: Bund hält die Kappe im Gehäuse")
        # Druck ganz am Ende: Die Kappe kippt um den Bund gegenüber, der Stößel in der Mitte muss trotzdem schalten
        y, l = g.TASTEN[n][:2]
        halb, v = l / 2 + g.BUND, 0.0
        for s in (-1, 1):
            a = cq.Vector(g.BUND_X1, y - s * halb, 0)
            schraeg = [q.rotate(a, a + cq.Vector(0, 0, 1), s * math.degrees(math.atan((luft + g.TASTER_HUB) / halb))) for q, _ in k]
            v += sum(volumen([(q, q.BoundingBox()) for q in schraeg], t) for t in (alle["frontschale"], alle["traeger"], ohne))
        melde(v < 0.01, f"Taste {n}: schaltet auch bei Druck am Ende der Kappe ({v:.2f} mm³)")
    ueber = g.X1 + g.REC_RAND - max(b.xmax for _, b in alle["taste_rec"])
    melde(0.15 <= ueber, f"REC liegt {ueber:.2f} mm unter dem Schutzrand")

    # Schieber
    tief = g.KNAUF_Y - g.Y0
    melde(0.5 <= tief <= 1.0, f"Schieber {tief:.2f} mm versenkt (0,5 bis 1)")
    aus = koerper(g.schieberkappe(aus=True))
    v = volumen(aus, alle["frontschale"]) + volumen(aus, alle["rueckdeckel"])
    melde(v < 0.01, "Schieberkappe: Stellung AUS frei")

    # Fügespiele
    for a, b, soll in (("rueckdeckel", "zusatzplatine", 0.14), ("traeger", "zusatzplatine", 0.0), ("rueckdeckel", "fussplatine", 0.14),
                       ("display", "frontschale", 0.19), ("akku", "frontschale", 0.15), ("akku", "traeger", 0.15),
                       ("akku", "fussplatine", 0.15), ("akku", "zusatzplatine", 0.15), ("platine", "frontschale", 0.25),
                       ("motor", "akku", 0.5), ("motor", "zusatzplatine", 0.25), ("schieberkappe", "frontschale", 0.14),
                       ("schieberkappe", "rueckdeckel", 0.14), ("schieberkappe", "platinenschraube_1", 0.14), ("magnet_1", "fussplatine", 0.1),
                       ("fussplatine", "frontschale", 0.14), ("display", "fpc_buchse", 0.19),
                       ("zusatzplatine", "taster_pwr", 0.2), ("zusatzplatine", "taster_boot", 0.2),
                       ("rueckdeckel", "j6_akku", 0.29), ("rueckdeckel", "j2_lautsprecher", 0.29), *(("taste_" + n, "frontschale", 0.14) for n in g.TASTEN)):
        d = abstand(alle[a], alle[b], soll + 0.2)
        melde(d >= soll, f"Abstand {a} / {b}: {'über ' if d == soll + 0.2 else ''}{d:.2f} mm (mindestens {soll})")

    # Akku: Quellen und Abstand zum Display
    frei = g.ZELLE_Z1 - g.ZELLE[2] - br.PANEL_Z1
    melde(frei >= g.ZELLE[2] * (g.QUELLEN - 1) + 0.2, f"Zelle hat nach vorn {frei:.2f} mm Luft, zum Quellen nötig "
                                                      f"{g.ZELLE[2] * (g.QUELLEN - 1):.2f} + 0,2")

    # Flexleitung und Fenster
    melde(g.FLEX_R - g.FLEX_T >= 1.0, f"Flexleitung: Innenradius {g.FLEX_R - g.FLEX_T:.1f} mm (mindestens 1,0 [A], Datenblatt nennt keinen Wert)")
    tief = g.flex_spitze() - g.J10_KONTAKT
    melde(tief >= 0.3, f"Flexleitung: {g.FLEX_L} mm lang, Spitze auch im ungünstigsten Fall {tief:.2f} mm auf den Kontakten von J10 (mindestens 0,3)")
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


UNTEN = g.box(-20, 60, 55, 100, -20, 20)     # nur dieser Teil des Geräts kommt dem Dock nahe
SCHALEN = ("frontschale", "rueckdeckel")


def dock_pruefen(druck, dock):
    einbau, dock_einbau = g.innenteile(), {k: koerper(v) for k, v in g.dockeinbau().items()}
    masse = MASSE_INNEN + DICHTE["druck"] * sum(k.Volume() for s in druck.values() for k in s.solids().vals())
    dock = {k: koerper(v) for k, v in dock.items()}
    rein = {n: koerper(g.ins_dock(druck[n].intersect(UNTEN))) for n in SCHALEN}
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

    # USB-Stecker: Griff 12,4 x 6,5 x 25 mm (Obergrenze der USB-C-Spezifikation 12,35 x 6,5) auf dem ganzen Weg von außen
    y = g.Y1 + g.AUFLAGE - 1.58
    griff = koerper(g.ins_dock(g.rbox(17.5 - 6.2, 17.5 + 6.2, y - 3.25, y + 3.25, 30, 55, 1.0)))
    v = sum(volumen(griff, dock[n]) for n in dock)
    luft = g.BUCHT_Y - griff[0][1].ymax
    melde(v < 0.01 and luft < 0, f"USB-Stecker: Griff frei ({v:.2f} mm³), ragt {-luft:.0f} mm in die Aussparung")

    # Stand: 1,6 N seitlich auf HOCH
    md = DICHTE["druck"] * sum(k.Volume() for t in dock.values() for k, _ in t) + 9.0
    md += DICHTE["stahl"] * sum(dock_einbau[f"stahl_{i}"][0][0].Volume() for i in (0, 1))
    hebel = g.ins_dock(cq.Workplane(obj=cq.Vertex.makeVertex(0, g.TASTEN["hoch"][0], 2))).val().toTuple()[2]
    halb = g.FUSS_X + 5
    braucht = 1.6 * hebel / (halb * 9.81e-3)
    melde(masse + md >= braucht, f"Stand: Gerät {masse:.0f} g + Dock {md:.0f} g, nötig {braucht:.0f} g bei 1,6 N auf HOCH in {hebel:.0f} mm Höhe")

    # Stand: Druck von vorn oben, Kippkante ist der hintere Rand der Füße
    hinten = max(y for _, y in g.FUESSE) + 5
    stahl = [dock_einbau[f"stahl_{i}"][0][0] for i in (0, 1)]
    mitte = g.ins_dock(cq.Workplane(obj=cq.Vertex.makeVertex(*((a + b) / 2 for a, b in ((g.X0, g.X1), (g.Y0, g.Y1), (g.Z0, g.Z1)))))).val().toTuple()[1]
    teile = [(masse, mitte)] + [(DICHTE["druck"] * k.Volume(), k.Center().y) for t in dock.values() for k, _ in t]
    teile += [(DICHTE["stahl"] * k.Volume(), k.Center().y) for k in stahl]
    kraft = sum(m * (hinten - y) for m, y in teile) * 9.81e-3 / hebel
    melde(kraft >= 1.6, f"Stand von vorn: kippt ab {kraft:.1f} N in {hebel:.0f} mm Höhe (mindestens 1,6), Gerät mittig bei y = {mitte:.0f}, Kippkante {hinten:.0f}")


def einlegen(druck, dockschale):
    """Gerade von oben: richtig herum frei, sonst schon weit über den Stiften blockiert."""
    hoch = g.ins_dock(cq.Workplane(obj=cq.Edge.makeLine(cq.Vector(0, 1, 0), cq.Vector(0, 0, 0)))).val()
    r = hoch.endPoint() - hoch.startPoint()

    x0, x1 = g.X0 - 2, g.X1 + 2                           # nur die Tasche, das spart die halbe Rechenzeit
    tasche = koerper(g.cut(dockschale, g.box(-99, x0, -99, 99, -9, 99), g.box(x1, 99, -99, 99, -9, 99), g.box(-99, 99, 17, 99, -9, 99)))

    def stoss(teil, s):
        return volumen(verschoben(teil, r.x * s, r.y * s, r.z * s), tasche)

    richtig = [k for n in SCHALEN for k in koerper(g.ins_dock(druck[n].intersect(UNTEN)))]
    v = max(stoss(richtig, s) for s in (0, 0.5, 1, 2, 4, 6, 8, 10, 12, 15, 20))
    melde(v < 0.01, f"Einlegen richtig herum: frei auf dem ganzen Weg ({v:.2f} mm³)")
    mitte = cq.Vector((g.X0 + g.X1) / 2, (g.Y0 + g.Y1) / 2, (g.Z0 + g.Z1) / 2)
    for text, ax in (("Display nach hinten", (0, 1, 0)), ("auf dem Kopf", (0, 0, 1)), ("auf dem Kopf, Display nach hinten", (1, 0, 0))):
        falsch = []
        for n in SCHALEN:
            s = druck[n].val().rotate(mitte, mitte + cq.Vector(*ax), 180)
            falsch += koerper(g.ins_dock(cq.Workplane(obj=s).intersect(UNTEN)))
        frei = next((s for s in range(0, 21) if stoss(falsch, s) < 1.0), 21)
        melde(frei >= 5, f"Einlegen {text}: blockiert {frei} mm über der Auflage (mindestens 5, Stifte stehen {g.STIFT_Z - g.AUFLAGE:.1f} vor)")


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
    fehler = 0
    with ProcessPoolExecutor() as pool:
        laeufe = [pool.submit(auftrag, "bauen", (b,), aenderungen) for b in bauteile]
        s = {b: f.result()[0] for b, f in zip(bauteile, laeufe)}
        print(f"       gebaut in {time.time() - t0:.0f} s", flush=True)
        druck = {"frontschale": s["frontschale"], "rueckdeckel": s["deckel"], "traeger": s["traeger"],
                 "schieberkappe": s["schieberkappe"], **{"taste_" + n: s[n] for n in g.TASTEN}}
        dock = {n: s[n] for n in ("dockschale", "dockboden")}
        laeufe = [pool.submit(auftrag, f, a, aenderungen) for f, a in (
            ("durchdringung", (druck,)), ("montage", (druck,)), ("geraet_pruefen", (druck,)), ("dock_pruefen", (druck, dock)),
            ("gewinde", (druck, dock)), ("einlegen", (druck, dock["dockschale"])),
            *(("druckbar", (n, t)) for n, t in {**druck, **dock}.items()),
            *(("wandstaerke", (n, t, WAND_MIN.get(n, 0.7))) for n, t in {**druck, **dock}.items()))]
        for f in laeufe:
            aus = f.result()[1]
            fehler += sum(z.startswith("FEHLER") for z in aus)
            print("\n".join(aus), flush=True)

    print(f"\n{fehler} Verletzungen, {time.time() - t0:.0f} s" + ("" if fehler else ": alles in Ordnung"))
    sys.exit(1 if fehler else 0)


if __name__ == "__main__":
    main()
