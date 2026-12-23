"""Cerebro Rev K: Gehäuse (Variante C, hochkant) und Dock, parametrisch in CadQuery.

Gerätekoordinaten wie in bauraum.py: x nach rechts, y nach unten (USB-C oben), z nach hinten, mm.
Dockkoordinaten: x nach rechts, y nach hinten, z nach oben, 0 = Unterkante der Bodenplatte. `ins_dock()` stellt um.

NICHTS IST NACHGEMESSEN. Kennung hinter jedem Maß: [D] Datenblatt, [S] STEP oder Zeichnung, [A] angenommen,
[F] frei gewählt. Vor dem ersten Druck die Messliste in ../README.md, Abschnitt 8, abarbeiten.

Aufruf: python gehaeuse.py            schreibt STEP und STL je Druckteil nach export/
        python bilder.py              zeichnet die Bilder
        python pruefen.py             prüft alles, Exit-Code 1 bei Verletzung
"""

import math
import sys
from pathlib import Path

import cadquery as cq

import bauraum as br
from bauraum import BOARD, box

HERE = Path(__file__).parent
V = next(v for v in br.VARIANTS if v.key == "c_kabel")

# --- Zukaufteile, nur der Lautsprecher ist nachgemessen ---
LAUTSPRECHER = (14.45, 10.49, 4.27)          # gemessen 23.12.2026
LAUTSPRECHER_POS = (12.5, 10.5, 6.0)         # [F] Mitte x, Mitte y, Rückseite z (Fenster der Zusatzplatine)
ZELLE = (31.0, 37.5, 8.5)                    # [A] Ampul 803035 mit Schutzplatine: Breite, Höhe, Dicke
QUELLEN = br.SWELL                           # [A] 10 % Quellreserve in der Dicke
LRA = (4.35, 12.0, 4.0)                      # [D] VLV041235L: 3,5 mit Schaum und Klebeband, Länge, Breite
MAGNET_D, MAGNET_T = 5.0, 2.0                # [D] S-05-02-N52N
FLEX_R = 1.3                                 # [S] Außenradius der Faltung wie beim Panel von Waveshare
FLEX_T = 0.2                                 # [S]
FLEX_L = 14.4                                # [D S. 7] Glaskante bis Spitze
J10_KONTAKT = 11.6                           # [S] ab hier liegt die Leitung auf den Kontakten, Anschlag bei 12,4
MIKRO = (26.3, -2.5, 1.0)                    # [S] Schallöffnung oben auf dem Teil „MIC“ (Waveshare-STEP)
LOECHER = ((3.0, -2.3), (31.0, -2.3), (3.0, 41.7), (31.0, 41.7))   # [S] 4 x 2,1 in der Hauptplatine
HEBEL_Y = -5.1                               # [S] Ende des Hebels SSSS811101
HEBEL_X, HEBEL_WEG = 28.1, 1.5               # [S] Mitte bei EIN (zur USB-Buchse), Weg bis AUS [D]
STOESSEL_X = 36.5                            # [S] Ende der Stößel EVQ-P7 auf der Zusatzplatine
TASTER_HUB = 0.2                             # [D]
LED = (35.91, 54.35, 3.3)                    # [S] Vorderseite und Mitte der LED
STIFT_Z, STIFT_FREI, STIFT_HUB = 6.48, 0.70, 1.40   # [D] Mill-Max 0907: Höhe, Arbeitshub, ganzer Hub

# --- Innenraum und Außenmaß ---
WAND, WAND_VORN, WAND_HINTEN = 2.8, 2.1, 1.6  # [F] Seiten: Platz für die Dichtnut. Vorn: Scheibe liegt vertieft
SCHEIBE_EIN = 0.3                            # [F] Scheibe unter der Vorderkante: Beim Sturz auf die Fläche trifft der Rahmen
XI0, XI1 = br.INNER_X[0] - br.GAP, br.INNER_X[1] + br.GAP
YI0 = -4.3
ZI0, ZI1 = br.PANEL_Z0 - br.FRONT_GAP, br.envelope(br.build(V))[2][1] - br.WALL_BACK
X0, X1 = XI0 - WAND, XI1 + WAND
Y0 = YI0 - 2.9                               # [F] Dichtnut läuft außen am Schieberhebel vorbei
Y1 = br.ACTIVE[2] + br.ACTIVE[3] - Y0        # Rand unter dem Display so breit wie darüber
Z0, Z1 = ZI0 - WAND_VORN, ZI1 + WAND_HINTEN
YI1 = Y1 - WAND
MITTE_Z = (Z0 + Z1) / 2
R_ECKE, R_KANTE = 4.0, 3.0                  # [F] mehr an der Ecke macht den Steg der Öse zu dünn
NAHT = 6.2                                   # [F] Trennebene Frontschale / Rückdeckel, knapp über dem Tastenfeld
NUT_AUSSEN, DICHT_B, DICHT_T = 1.0, 0.8, 0.6  # [F] Dichtnut im Deckel: Abstand von außen, Breite, Tiefe. Silikonschaum 0,8 x 1,0
SP = 0.15                                    # [F] Fügespiel je Seite, SLS PA12
ZP_VORN, ZP_HINTEN = V.db_z0, V.db_z0 + V.db_t       # Ebenen der Zusatzplatine

# --- Fenster und Scheibe ---
FENSTER_LUFT = 0.4                           # [F] je Seite um die aktive Fläche
SCHEIBE_T, SCHEIBE_RAND = 0.75, 2.4          # [F] PC 0,75 hartbeschichtet, Kleberand
KLEBER = 0.05                                # [A] Klebefilm

# --- Tasten: Mitte y, Länge, Mitte z, Breite. y folgt den Tastern der Zusatzplatine [S], z der Gehäusemitte ---
TASTEN = {"hoch": (11.3, 10.0, MITTE_Z, 4.0), "runter": (24.6, 10.0, MITTE_Z, 4.0), "rec": (48.7, 15.0, MITTE_Z, 6.0)}
KAPPE_UEBER, REC_RAND = 0.6, 0.8             # README Abschnitt 3
KAPPE_LUFT, BUND = 0.2, 0.6                  # [F] Führungsspiel je Seite, Rückhaltung ringsum
BUND_LUFT = 0.15                             # [F] Bund bis Anschlag in der Schale
MEMBRAN_T = 0.2                              # [F] Silikon, dichtet und hält die Kappe außen
MEMBRAN_X = STOESSEL_X + 0.1                 # [F] Leerweg, damit Drucktoleranz den Taster nicht vorspannt
BUND_X0, BUND_X1 = MEMBRAN_X + MEMBRAN_T, 37.4

# --- Zelle: klebt am Rückdeckel, quillt nach vorn in den freien Raum vor dem Display ---
ZELLE_X, ZELLE_Y = XI0 + 0.2, br.cell_box(V)[2]
ZELLE_Z1 = ZI1 - 0.15                        # Klebestreifen 0,15 [A]
LRA_Y = 57.3                                 # [F] so weit oben wie möglich: Abstand zum Magneten

# --- Unterkante ---
KONTAKTE = (13.0, 17.5, 22.0)                # [S] Fußplatine
KONTAKT_Z = 1.6
MAGNETE = (8.0, 27.0)                        # [F] symmetrisch zur Mitte 17,5
MAGNET_HAUT = 0.85                           # [F] Wand zwischen Magnet und Unterkante
FUSS_Y = Y1 - 3.85                           # [S] Kontakte enden bündig mit der Unterkante
EINBAU_Y = 3.3                               # [F] so weit rückt die Fußplatine nach unten, bis die Kontakte im Loch sitzen
NUT_X, NUT_B, NUT_Y, NUT_Z = 34.3, 3.8, Y1 - 15.25, 7.5   # [F] Kodiernut hinten rechts, Schraube im Nutgrund
SCHRAUBEN = tuple((x, FUSS_Y - 5.2) for x in (NUT_X, XI0 + XI1 - NUT_X))   # [F] M2 x 8 Senkkopf, A2, mit Dichtring

# --- Dock ---
NEIGUNG = 15.0
DOCK_H = 22.0                                # Höhe der Kontaktmitte über dem Tisch, aus dock/README.md
DOCK_B, DOCK_T, DOCK_Y0, DOCK_TOP = 92.0, 86.0, -20.0, 31.0   # [F] Breite und Tiefe gegen Kippen, siehe pruefen.py
DOCK_WAND, DOCK_R = 2.4, 12.0
TASCHE_LUFT = 0.35                           # [F] Gerät zu Tasche je Seite
AUFLAGE = 5.8                                # dock/README.md: Gerät über Platinenoberseite
DOCK_HAUT = 0.6                              # [F] Wand über den Dockmagneten
STAHL = (15.0, 63.0, 25.0)                   # [F] Flachstahl 25 x 15, zwei Stücke zu 63 mm
STAHL_Y = 23.0                               # [F] Mitte der Stahlstücke
BUCHT_X, BUCHT_Y, BUCHT_Z = 13.0, 46.0, 22.0  # [F] Aussparung hinten, damit der USB-Stecker erreichbar bleibt
STAHL_X = 33.2                               # [F] Abstand der Stahlstücke von der Mitte


def cyl(x, y, z, r, h, axis="Z"):
    """Zylinder ab (x, y, z) in Richtung +axis."""
    d = {"X": (1, 0, 0), "Y": (0, 1, 0), "Z": (0, 0, 1)}[axis]
    return cq.Workplane(obj=cq.Solid.makeCylinder(r, h, cq.Vector(x, y, z), cq.Vector(*d)))


def cone(p, d, r0, r1, h):
    return cq.Workplane(obj=cq.Solid.makeCone(r0, r1, h, cq.Vector(*p), cq.Vector(*d)))


def rbox(x0, x1, y0, y1, z0, z1, r, axis="Z"):
    """Quader, Kanten parallel zu axis verrundet."""
    return box(x0, x1, y0, y1, z0, z1).edges("|" + axis).fillet(r)


def _solids(parts):
    return [s for p in parts for s in p.solids().vals()]


def fuse(base, *parts):
    """Alle Körper in einem Schritt vereinigen: um ein Vielfaches schneller als einzeln."""
    return cq.Workplane(obj=base.val().fuse(*_solids(parts)))


def cut(base, *parts):
    return cq.Workplane(obj=base.val().cut(*_solids(parts)))


def fertig(s):
    """Überflüssige Kanten entfernen, genau einen gültigen Körper liefern."""
    s = s.val().clean()
    n = len(s.Solids())
    assert n == 1 and s.isValid(), f"{n} Körper, gültig: {s.isValid()}"
    return cq.Workplane(obj=s.Solids()[0])


def huelle(g=0.0):
    """Außenform des Geräts, um g vergrößert."""
    b = box(X0 - g, X1 + g, Y0 - g, Y1 + g, Z0 - g, Z1 + g)
    b = b.edges("|Z").fillet(R_ECKE + g)
    return b.faces("<Z or >Z").edges().fillet(R_KANTE + g)


def fenster(rand, z0, z1, r):
    x0, x1, y0, y1 = br.ACTIVE
    return rbox(x0 - rand, x1 + rand, y0 - rand, y1 + rand, z0, z1, r)


def taste_box(name, plus, x0, x1, r=None):
    y, l, z, w = TASTEN[name]
    h = w / 2 + plus
    return rbox(x0, x1, y - l / 2 - plus, y + l / 2 + plus, z - h, z + h, r or min(1.8 + plus, h - 0.05), "X")


STUETZEN = ((5.0, 9.5), (25.5, 30.0))        # [F] x-Bereiche der Stützen hinter der Fußplatine
# Auflagen der Zusatzplatine: y-Bereiche links und rechts, dazu Nut in der Seitenwand
LINKS = ((-0.8, 2.9), (8.3, 13.2), (37.3, 43.0))
RECHTS = ((-3.6, 0.2), (14.2, 21.6), (42.7, 46.2))
SCHUERZE = (("L", 19.5, 36.0), ("L", 47.0, 82.0), ("R", 32.2, 38.8), ("R", 59.0, 78.5))
RAST = (("L", 23.0, 32.0), ("L", 52.0, 60.0), ("L", 70.0, 78.0), ("R", 33.0, 38.0), ("R", 61.0, 68.0), ("R", 71.0, 77.5))
ZUNGEN = ((1.5, 8.5), (15.0, 22.0))
KNAUF = (3.0, 1.6, 4.5)                      # Breite, z von, z bis der Schieberkappe
KNAUF_Y = Y0 + 0.6                           # [F] versenkt
KAPPE_FREI = 35.6                            # rechtes Ende der Auflagen, Platz für schräg gedrückte Kappen
LICHT_R = 0.75                               # Lichtleiter Ø 1,5
OESE_R, OESE_D = 3.8, 1.9                    # [F] Bogenradius um die Gehäuseecke, Kanal für Kordel bis 1,5 mm
RASTER, PUNKT_D = 1.8, 1.1                  # [F] Punktraster des Lautsprechers, bleibt innerhalb des Schaumrahmens
KANAL = (27.25, 30.45)                       # Weg des Hebels beim Einsetzen der Zusatzplatine


def dichtring(z0, z1, breite=DICHT_B, a=NUT_AUSSEN):
    """Umlaufender Ring in der Trennfuge, außen an allen Taschen vorbei."""
    b = a + breite
    return cut(*(rbox(X0 + q, X1 - q, Y0 + q, Y1 - q, z0 - e, z1 + e, R_ECKE - q) for q, e in ((a, 0), (b, 1))))


def oese(r):
    """Gebogener Kanal in der linken oberen Ecke, in der Mitte der Gehäusedicke."""
    return cq.Workplane(obj=cq.Solid.makeTorus(OESE_R, r, cq.Vector(X0, Y0, MITTE_Z), cq.Vector(0, 0, 1)))


def lochbild():
    """Punktraster über dem Lautsprecher: 7 x 5 Punkte ohne die Ecken."""
    lx, ly, _ = LAUTSPRECHER_POS
    return [(lx + i * RASTER, ly + j * RASTER) for i in range(-3, 4) for j in range(-2, 3) if abs(i) + abs(j) < 5]


def tastenfeld():
    """Taschen für Membran und Bund, von innen und nach hinten offen."""
    r = TASTEN["rec"]
    h, n = TASTEN["hoch"], TASTEN["runter"]
    m = BUND + 1.0
    return [box(XI1 - 1, BUND_X0, h[0] - h[1] / 2 - m, n[0] + n[1] / 2 + m, h[2] - h[3] / 2 - m, NAHT + 1),
            box(XI1 - 1, BUND_X0, r[0] - r[1] / 2 - m, r[0] + r[1] / 2 + m, r[2] - r[3] / 2 - m, NAHT + 1),
            *(taste_box(k, BUND + KAPPE_LUFT, XI1 - 1, BUND_X1 + BUND_LUFT) for k in TASTEN),
            *(taste_box(k, KAPPE_LUFT, XI1, X1 + 3) for k in TASTEN)]


def wand(seite, y0, y1, a, b, z0, z1):
    """Quader in der Seitenwand, a und b von der Innenwand nach außen gemessen."""
    return box(XI0 - b, XI0 - a, y0, y1, z0, z1) if seite == "L" else box(XI1 + a, XI1 + b, y0, y1, z0, z1)


def mulde(x0, x1, z0, z1, tiefe, plus):
    """Griffmulde in der Oberkante: unten Schlitzmaß, außen um plus größer."""
    w, h = x1 - x0, z1 - z0
    return (cq.Workplane("XZ", origin=((x0 + x1) / 2, Y0 + tiefe, (z0 + z1) / 2)).rect(w, h)
            .workplane(offset=tiefe).rect(w + 2 * plus, h + 2 * plus).loft())


def frontschale():
    s = huelle().intersect(box(-50, 90, -50, 150, -50, NAHT))
    innen = box(XI0, XI1, YI0, YI1, ZI0, 20).edges("|Z").fillet(0.8)
    s = s.cut(innen)

    # Unterkante: Magnettaschen, Schraubdome, Ösenkanal, Löcher für die Mill-Max 1944
    my = Y1 - MAGNET_HAUT - MAGNET_T
    s = fuse(s, *(cyl(x, my, KONTAKT_Z, MAGNET_D / 2 + 0.85, YI1 - my + 0.1, "Y") for x in MAGNETE),
             *(cyl(*p, ZI0 - 0.1, 1.75, 5.0 - ZI0 + 0.1) for p in SCHRAUBEN),
             *(box(min(p[0], q), max(p[0], q), p[1] - 0.6, p[1] + 0.6, ZI0 - 0.1, 4.0)
               for p, q in zip(SCHRAUBEN, (XI1 + 0.1, XI0 - 0.1))),
             oese(OESE_D / 2 + 0.6).intersect(box(X0 + 1, 5, Y0 + 1, 5, -9, 9)))
    weg = []
    weg += [cyl(x, YI1 - 1, KONTAKT_Z, 1.75, 5, "Y") for x in KONTAKTE]      # runde Löcher, mit Silikon abgedichtet
    weg += [oese(OESE_D / 2)]
    weg += [cyl(x, my - 1, KONTAKT_Z, MAGNET_D / 2 + 0.1, MAGNET_T + 1, "Y") for x in MAGNETE]
    weg += [cyl(*p, ZI0 + 0.7, 0.8, 10) for p in SCHRAUBEN]

    # Fenster mit Klebetasche für die Scheibe
    weg += [fenster(FENSTER_LUFT, Z0 - 1, ZI0 + 1, 0.8),
            fenster(SCHEIBE_RAND + SP, Z0 - 1, Z0 + SCHEIBE_EIN + SCHEIBE_T + KLEBER, 2.1)]

    # Rechte Kante: Schutzrand um REC, Steg zwischen HOCH und RUNTER
    steg = (TASTEN["hoch"][0] + TASTEN["runter"][0]) / 2
    s = fuse(s, taste_box("rec", KAPPE_LUFT + 0.8, X1 - 0.5, X1 + REC_RAND).faces(">X").edges().chamfer(0.35),
             rbox(X1 - 0.5, X1 + KAPPE_UEBER, steg - 0.6, steg + 0.6, MITTE_Z - 1.8, MITTE_Z + 1.8, 0.55, "X"))
    weg += tastenfeld()

    # Seitenwände: Nuten für den Träger, Falz und Rasten für den Deckel
    weg += [wand(q, y0 - SP, y1 + SP, -0.1, 0.9, -3.05, NAHT + 1)
            for q, y0, y1 in [("L", *r) for r in LINKS] + [("R", *RECHTS[0])]]
    weg += [wand(q, y0 - 0.2, y1 + 0.2, -0.1, 0.95, ZP_HINTEN - 0.05, NAHT + 1) for q, y0, y1 in SCHUERZE]
    weg += [wand(q, y0 - 0.3, y1 + 0.3, 0.5, 1.4, 4.55, 5.2) for q, y0, y1 in RAST]

    # Oberkante: USB-C, Mikrofon, Schieber, Schlitze für die Zungen des Deckels
    ux, uz = (BOARD["usb_c"][0] + BOARD["usb_c"][1]) / 2, (BOARD["usb_c"][4] + BOARD["usb_c"][5]) / 2
    kb, kz0, kz1 = KNAUF
    sx0, sx1 = HEBEL_X - kb / 2 - SP, HEBEL_X + HEBEL_WEG + kb / 2 + SP
    weg += [rbox(ux - 6.3, ux + 6.3, Y0 - 1, YI0 + 1, uz - 3.4, uz + 3.4, 3.0, "Y"),   # Stecker bis 12,35 x 6,5
            cyl(MIKRO[0] - 1.1, Y0 - 1, 0.2, 0.5, 4, "Y"),
            box(24.4, 33.3, YI0 - 0.6, YI0 + 0.1, kz0 - 0.5, kz1 + 0.55),
            box(sx0, sx1, Y0 - 1, YI0, kz0 - SP, kz1 + SP),
            mulde(sx0, sx1, kz0 - SP, kz1 + SP, 0.4, 0.4),
            box(*KANAL, HEBEL_Y - 0.15, YI0 + 0.1, kz1, NAHT + 1),
            *(box(a - 0.2, b + 0.2, YI0 - 0.75, YI0 + 0.1, 4.4, 5.4) for a, b in ZUNGEN),
            *(cyl(x, y, -0.3, 2.1, 20) for x, y in LOECHER[:2])]            # Köpfe der Platinenschrauben

    weg.append(box(13.6, 21.6, Y1 - 0.6, Y1 + 1, NAHT - 0.8, NAHT + 1))      # Kerbe zum Aufhebeln, außerhalb der Dichtung
    return fertig(cut(s, *weg))                           # linke Kante bleibt zu: Karte, PWR und BOOT nur bei offenem Gerät


def deckel():
    d = huelle().intersect(box(-50, 90, -50, 150, NAHT, 50))
    d = d.cut(box(XI0, XI1, YI0, YI1, 0, ZI1).edges("|Z").fillet(1.6))   # rund: innen neben der Dichtnut bleibt Wand
    o = ZI1 + 0.05                                        # Rippen greifen 0,05 in die Decke
    zp = ZP_HINTEN + 0.2                                  # Schaumband auf den Rippen füllt die Luft zur Zusatzplatine

    # Falz mit Rasten, Zungen in der Oberkante
    zu = [wand(q, y0, y1, 0.05, 0.8, zp - 0.1, NAHT + 0.1) for q, y0, y1 in SCHUERZE]
    for q, y0, y1 in RAST:
        s, x = (-1, XI0 - 0.8) if q == "L" else (1, XI1 + 0.8)
        zu.append(cq.Workplane("XZ", origin=(0, y1, 0)).polyline(
            [(x - s * 0.1, 4.55), (x + s * 0.45, 4.85), (x + s * 0.45, 4.95), (x - s * 0.1, 5.15)]).close().extrude(y1 - y0))
    for a, b in ZUNGEN:
        zu += [box(a, b, YI0 + SP, YI0 + 1.1, zp - 0.05, o), box(a, b, YI0 - 0.6, YI0 + 1.1, zp - 0.05, 5.25)]

    # Niederhalter der Zusatzplatine über den Auflagen des Trägers
    for r in ((-0.9, 0.3, -3.0, 2.8), (-0.9, 0.3, 8.4, 13.1), (-0.9, 0.3, 37.4, 42.9), (33.2, 35.85, -3.3, 0.1),
              (34.6, 35.85, 14.3, 21.5), (34.6, 35.85, 42.8, 46.0), (31.4, 35.85, 51.5, 52.4), (20.7, 21.7, 5, 26)):
        zu.append(box(*r, zp, o))

    # Akkufach: Rippen oben, rechts und unten, Decke bleibt glatt
    zu += [box(1, 9, 44.2, 45.3, 1.6, o), box(12, 19, 44.2, 45.3, 1.6, o),
             box(30.35, 31.15, 58, 80, 2.5, o), box(3, 12, FUSS_Y - 0.1, FUSS_Y + 0.9, 5.7, o),
             box(20, 30, FUSS_Y - 0.1, FUSS_Y + 0.9, 5.7, o)]
    ende = ZELLE_Y + ZELLE[1] + 0.3
    zu += [box(a, b, ende, ende + 1.1, 1.6, o) for a, b in ((4, 12), (20, 28))]
    # Stützen hinter der Fußplatine: nehmen den Druck der Federstifte auf, nicht die Lötstellen
    zu += [box(a, b, FUSS_Y - 1.4, FUSS_Y - SP, 1.0, o) for a, b in STUETZEN]

    # Kodiernut: greift nur in richtiger Lage über die Rippe im Dock
    n = NUT_B / 2
    ecke = rbox(XI0 + SP, XI1 - SP, YI0 + SP, YI1 - SP, 0, 20, 0.9)    # Innenecke der Frontschale ist gerundet
    zu += [q.intersect(ecke) for q in (box(31.2, 50, NUT_Y - 1.1, 199, NAHT - 0.45, o), box(-9, 3.4, SCHRAUBEN[1][1] - 2.6, SCHRAUBEN[1][1] + 2.6, NAHT - 0.45, o),
                                      *(cyl(*p, 5.15, 1.9, 2) for p in SCHRAUBEN))]
    zu += [box(31.2, XI1 + 0.1, NUT_Y - 1.1, YI1 + 0.1, NAHT + 0.05, o),
           box(XI0 - 0.1, 3.4, SCHRAUBEN[1][1] - 2.6, SCHRAUBEN[1][1] + 2.6, NAHT + 0.05, o)]
    weg = [rbox(NUT_X - n, NUT_X + n, NUT_Y, Y1 + 5, NUT_Z, 20, 1.5)]
    for p in SCHRAUBEN:
        weg += [cyl(*p, 0, 1.1, 20), cyl(*p, NUT_Z, 2.0, 5), cone((*p, NUT_Z + 0.01), (0, 0, -1), 2.0, 1.1, 0.9)]

    # Punktraster für den Lautsprecher
    weg += [cyl(x, y, 5, PUNKT_D / 2, 9) for x, y in lochbild()]
    return fertig(cut(fuse(d, *zu), *weg, dichtring(NAHT - 1, NAHT + DICHT_T)))


def traeger():
    """Innenrahmen: liegt auf Stufen der Frontschale, trägt Haupt- und Zusatzplatine, entlastet das Displayglas."""
    a, b, u, o = XI0 + 0.15, XI1 - 0.15, -3.0, BOARD["platine"][4]
    t = box(a, b, -4.1, 43.7, u, o).edges("|Z").edges("<Y").fillet(0.9)
    t = cut(t, box(8.5, 34.0, -0.8, 20.2, -9, 9), box(10.9, 23.1, -9, -0.7, -9, 9),
            box(2, 32, 21, 40, o - 0.6, 9), box(25.0, 27.6, -4.2, -2.4, o - 0.7, 9))
    t = fuse(t, box(a, 8.5, -4.1, 0.6, ZI0 + 0.05, u + 0.1).edges("|Z").edges("<X").edges("<Y").fillet(0.9),
             box(25.2, b, -4.1, 0.6, ZI0 + 0.05, u + 0.1).edges("|Z").edges(">X").edges("<Y").fillet(0.9),
             box(8.4, 25.3, -1.5, -0.7, ZI0 + 0.05, -1.8),              # verdeckt die Flexleitung in der USB-Öffnung
             box(30.35, b, 43.6, 57.0, u, -1.2))
    t = t.cut(box(25.2, 34.0, -0.8, 0.7, -2.6, 9))
    for x0, x1 in ((1.0, 5.5), (28.5, 33.0)):             # Haken über der Unterkante der Hauptplatine
        t = fuse(t, box(x0, x1, 43.6, 45.2, u, o), box(x0, x1, 43.95, 45.2, u, 1.0), box(x0, x1, 43.2, 45.2, 0.2, 1.0))
    t = fuse(t, *(box(XI0 - 0.75, -0.2, y0, y1, u, ZP_VORN) for y0, y1 in LINKS),
             *(box(XI0 - 0.75, -0.85, y0, y1, u, ZP_HINTEN - 0.05) for y0, y1 in LINKS),
             box(34.15, XI1 + 0.75, *RECHTS[0], u, ZP_VORN),
             *(box(34.15, KAPPE_FREI, y0, y1, u, ZP_VORN) for y0, y1 in RECHTS[1:]))
    y0, y1 = RECHTS[0]
    t = fuse(t, box(36.15, XI1 + 0.75, y0, y1, u, ZP_HINTEN - 0.05),
             box(34.3, b, 0.6, 1.6, u, ZP_HINTEN - 0.05),               # hält die Zusatzplatine in y
             box(31.4, KAPPE_FREI, 51.3, 52.5, u, ZP_VORN),
             box(30.35, 31.05, 46.6, 56.0, u, ZP_HINTEN - 0.05),        # fängt den Druck auf REC ab
             box(a, -0.15, 21.0, 36.7, o - 0.1, -0.2))                  # Karte kann nicht unter den Halter rutschen
    return fertig(cut(t, *(cyl(x, y, ZI0 + 0.8, 0.8, 9) for x, y in LOECHER[:2]),
                      cyl(X0, Y0, -9, OESE_R + OESE_D / 2 + 0.95, 20)))      # Platz für den Ösenkanal


def taste(name):
    y, l, z, _ = TASTEN[name]
    aussen = X1 + KAPPE_UEBER
    k = taste_box(name, 0, BUND_X0, aussen).faces(">X").edges().fillet(0.45)
    k = k.union(taste_box(name, BUND, BUND_X0, BUND_X1))
    if name == "hoch":                                    # ein Punkt
        k = k.union(cyl(aussen - 0.5, y, z, 0.9, 0.9, "X").faces(">X").edges().fillet(0.35))
    if name == "rec":                                     # Mulde, Querrillen, Bohrung für den Lichtleiter
        r = 60.0
        k = k.cut(cyl(aussen - 0.3 + r, y, z - 5, r, 10)).cut(lichtstab(LICHT_R + 0.05, 1))
        k = fertig(cut(k, *(cyl(aussen - 0.12, y + i * 1.5 - 0.6, z - 1.6, 0.4, 3.2) for i in range(-3, 4))))
    return k


def lichtstab(r, ueber=0.0):
    """Schräg: Die LED sitzt auf der Zusatzplatine höher als die Kappe in der Gehäusemitte."""
    a, b = cq.Vector(BUND_X0, LED[1], 2.8), cq.Vector(X1 + KAPPE_UEBER - 0.15, LED[1], 1.65)
    d = (b - a).normalized()
    return cq.Workplane(obj=cq.Solid.makeCylinder(r, (b - a).Length + 2 + 2 * ueber, a - d * (1 + ueber), d))


def lichtleiter():
    return lichtstab(LICHT_R).intersect(box(BUND_X0 + 0.05, X1 + KAPPE_UEBER - 0.15, 0, 99, -9, 9))


def membran(*namen):
    """Klares Silikon 0,2 von innen über Bund und Wand geklebt, ohne Loch: Die LED leuchtet hindurch."""
    m = 1.0 + BUND - 0.1
    y0 = min(TASTEN[n][0] - TASTEN[n][1] / 2 for n in namen) - m
    y1 = max(TASTEN[n][0] + TASTEN[n][1] / 2 for n in namen) + m
    _, _, z, w = TASTEN[namen[0]]
    return box(MEMBRAN_X, BUND_X0, y0, y1, z - w / 2 - m, NAHT - 0.15)


def schieberkappe(aus=False):
    b, z0, z1 = KNAUF
    x = HEBEL_X + (HEBEL_WEG if aus else 0)
    k = box(x - 3.5, x + 3.5, YI0 - 0.45, YI0 + 0.15, z0 - 0.35, z1 + 0.4)
    k = k.cut(box(x - 9, x + 9, YI0 - 0.05, 0, 0, 1.5))    # Platz für den Kopf der Platinenschraube
    k = k.union(box(x - b / 2, x + b / 2, KNAUF_Y, YI0, z0, z1).faces("<Y").edges("|Z").chamfer(0.25))
    return k.cut(box(x - 0.8, x + 0.8, HEBEL_Y - 0.15, 0, 2.2, 9))


def scheibe():
    return fenster(SCHEIBE_RAND, Z0 + SCHEIBE_EIN, Z0 + SCHEIBE_EIN + SCHEIBE_T, 2.0)


def druckteile():
    return {"frontschale": frontschale(), "rueckdeckel": deckel(), "traeger": traeger(),
            "taste_hoch": taste("hoch"), "taste_runter": taste("runter"), "taste_rec": taste("rec"),
            "schieberkappe": schieberkappe()}


def zuschnitte():
    """Keine Druckteile: Scheibe, Lichtleiter, Membranen, Dichtungen, Schaum."""
    x0, x1, y0, y1, z0, _ = br.DISPLAY["display"]
    lx, ly, lz = LAUTSPRECHER_POS
    l, w, _ = LAUTSPRECHER
    ux, uz = 16.98, -0.03                                 # Mitte der USB-Buchse [S]
    return {
        "scheibe": scheibe(), "lichtleiter": lichtleiter(),
        "membran_hoch_runter": membran("hoch", "runter"), "membran_rec": membran("rec"),
        "schaum_display": box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, ZI0, z0).cut(fenster(1.0, -9, 9, 0.8)),
        "schaum_mikrofon": box(24.6, 27.8, YI0 + 0.6, -1.0, 1.0, 2.1).cut(box(25.2, 27.0, -9, -1.9, -9, 9)),
        "schaum_lautsprecher": box(lx - l / 2, lx + l / 2, ly - w / 2, ly + w / 2, lz, ZI1 - MEMBRAN_T).cut(
            box(lx - l / 2 + 1.2, lx + l / 2 - 1.2, ly - w / 2 + 1.2, ly + w / 2 - 1.2, -9, 9)),
        "schallmembran_lautsprecher": box(lx - l / 2, lx + l / 2, ly - w / 2, ly + w / 2, ZI1 - MEMBRAN_T, ZI1),
        "schallmembran_mikrofon": box(MIKRO[0] - 2.3, MIKRO[0] + 0.3, YI0, YI0 + MEMBRAN_T, -0.95, 1.0),
        "dichtung_gehaeuse": dichtring(NAHT, NAHT + DICHT_T),
        "dichtung_usb": cut(rbox(ux - 6.9, ux + 6.9, YI0, YI0 + MEMBRAN_T, uz - 4.0, uz + 4.0, 3.6, "Y"),
                            rbox(ux - 4.4, ux + 4.4, -9, 0, uz - 1.55, uz + 1.55, 1.5, "Y")),
        "usb_stopfen": fuse(rbox(ux - 6.1, ux + 6.1, Y0, YI0 - 0.05, uz - 3.2, uz + 3.2, 2.9, "Y"),
                            rbox(ux - 4.1, ux + 4.1, YI0 - 0.1, 0, uz - 1.15, uz + 1.15, 1.1, "Y")),
    }


def lade_step(name):
    return cq.importers.importStep(str(HERE.parent / name / f"{name}.step"))


def zusatzplatine():
    """STEP aus KiCad: x wie im Gerät, y gespiegelt, Bauteile zur Hauptplatine."""
    return lade_step("zusatzplatine").rotate((0, 0, 0), (1, 0, 0), 180).translate((0, 0, ZP_HINTEN))


def fussplatine():
    return lade_step("fussplatine").rotate((0, 0, 0), (1, 0, 0), -90).translate((2.0, FUSS_Y, -2.5))


def hauptplatine():
    """Umriss mit Ausschnitten und Löchern, abgelesen aus dem Waveshare-STEP (nicht im Repository)."""
    p = rbox(*BOARD["platine"], 1.5)
    p = cut(p, box(12.5, 21.5, -5, 2.52, -9, 9), box(6.1, 27.9, 39.0, 50, -9, 9), box(9.25, 24.75, 38.1, 50, -9, 9))
    return cut(p, *(cyl(x, y, -5, 1.05, 10) for x, y in LOECHER))


def flex_spitze():
    """y der Spitze im ungünstigsten Fall: Leitung tritt ganz vorn am Panel aus und läuft im vollen Halbkreis."""
    return br.DISPLAY["display"][2] + FLEX_L - math.pi * (FLEX_R - FLEX_T / 2)


def flexleitung():
    y0, z0 = br.DISPLAY["display"][2], br.DISPLAY["display"][4]
    r = FLEX_R
    ring = cyl(9.3, y0, z0 + r, r, 15.4, "X").cut(cyl(9, y0, z0 + r, r - FLEX_T, 17, "X")).cut(box(0, 40, y0, 9, -9, 9))
    return ring.union(box(10.75, 23.25, y0, flex_spitze(), z0 + 2 * r - FLEX_T, z0 + 2 * r))


def senkschraube(x, y, z, laenge):
    return cone((x, y, z), (0, 0, -1), 1.9, 1.0, 0.9).union(cyl(x, y, z - laenge, 0.78, laenge))


def innenteile():
    """Alles, was nicht gedruckt oder zugeschnitten wird. Boards aus dem STEP im Repository."""
    t = {k: box(*d) for k, d in BOARD.items() if k not in ("platine", "j1_buchse")}
    b, h, d = ZELLE
    lx, ly, lz = LAUTSPRECHER_POS
    l, w, n = LAUTSPRECHER
    t.update({
        "platine": hauptplatine(), "display": box(*br.DISPLAY["display"]), "flexleitung": flexleitung(),
        "zusatzplatine": zusatzplatine(), "fussplatine": fussplatine(),
        "akku": rbox(ZELLE_X, ZELLE_X + b, ZELLE_Y, ZELLE_Y + h, ZELLE_Z1 - d, ZELLE_Z1, 1.0, "Y"),
        "motor": box(XI1 - LRA[0], XI1, LRA_Y, LRA_Y + LRA[1], 0.0, LRA[2]),
        "lautsprecher": box(lx - l / 2, lx + l / 2, ly - w / 2, ly + w / 2, lz - n, lz),
        **{f"deckelschraube_{i}": senkschraube(*p, NUT_Z, 8.0) for i, p in enumerate(SCHRAUBEN)},
        **{f"magnet_{i}": cyl(x, Y1 - MAGNET_HAUT - MAGNET_T, KONTAKT_Z, MAGNET_D / 2, MAGNET_T, "Y")
           for i, x in enumerate(MAGNETE)},
        **{f"platinenschraube_{i}": cyl(x, y, 0, 1.9, 1.3).union(cyl(x, y, -3.0, 0.78, 3.1))
           for i, (x, y) in enumerate(LOECHER[:2])},
    })
    return t


# ---------------------------------------------------------------- Dock

def ins_dock(s):
    """Gerätekoordinaten -> Dockkoordinaten. Kontaktmitte an der Unterkante landet bei (17,5, 0, DOCK_H)."""
    return s.translate((0, -Y1, -KONTAKT_Z)).rotate((0, 0, 0), (1, 0, 0), 270 - NEIGUNG).translate((0, 0, DOCK_H))


def dock_form(g=0.0, top=None):
    """Außenform des Docks, um g verkleinert."""
    top = DOCK_TOP if top is None else top
    return (cq.Workplane("XY").center(17.5, DOCK_Y0 + DOCK_T / 2).rect(DOCK_B - 2 * g, DOCK_T - 2 * g)
            .extrude(top, taper=5).edges("not(#Z)").edges("not |X").edges("not |Y").fillet(DOCK_R - g))


def dockplatine():
    """STEP aus KiCad: x 100..140 von links, y -100 = hintere Kante, Bauteile nach oben (zum Gerät)."""
    s = lade_step("dock").translate((-102.5, 125.0, -1.59)).rotate((0, 0, 0), (1, 0, 0), 90)
    return s.translate((0, Y1 + AUFLAGE, KONTAKT_Z))


PLATTE_LOECHER = [(17.5 + sx * 17, KONTAKT_Z + z) for sx in (-1, 1) for z in (22.0, -6.0)]
BODEN_SCHRAUBEN = ((-11.5, -15.0), (46.5, -15.0), (2.0, 39.0), (33.0, 39.0))   # vorn neben der Platine, vor dem Stahl
FUSS_X = DOCK_B / 2 - 8.9
FUESSE = tuple((17.5 + sx * FUSS_X, y) for y in (-9.0, 55.0) for sx in (-1, 1))


def kabelkanal(x, h, z0):
    y = Y1 + AUFLAGE - 1.58                               # Mitte der USB-Öffnung über der Platine
    return ins_dock(rbox(17.5 - x, 17.5 + x, y - h, y + h, z0, 80, 3.0, "Z"))


def bucht(w=0.0):
    """Aussparung in der Rückseite, rundum um w vergrößert."""
    return box(17.5 - BUCHT_X - w, 17.5 + BUCHT_X + w, BUCHT_Y - w, 99, -1, BUCHT_Z + w)


def dockschale():
    aussen = dock_form().faces(">Z").edges().fillet(3.0)
    d = aussen.cut(dock_form(DOCK_WAND, DOCK_TOP - DOCK_WAND))
    boden = Y1 + 3.0
    block = box(X0 - 2.6, X1 + 2.6, Y1 - 32.25, boden, Z0 - 2.6, Z1 + 2.6)
    regal = box(-2, 37, Y1, boden, 0, 27.0).cut(box(11.5, 23.5, 0, 200, 16, 90))
    d = d.union(ins_dock(block.union(regal)).intersect(aussen))
    zapfen = fuse(*(cyl(x, boden - 0.1, z, 3.0, AUFLAGE - 2.9, "Y") for x, z in PLATTE_LOECHER))
    d = d.union(ins_dock(zapfen))
    saeulen = fuse(*(cyl(x, y, 3.05, 3.2, 40) for x, y in BODEN_SCHRAUBEN))
    w = DOCK_WAND
    d = d.union(bucht(w).intersect(aussen).intersect(box(-99, 99, -99, 99, 3.05, 99)))
    platz = ins_dock(box(-4, 39, 0, 200, -7.9, 28))       # Raum der Platine
    d = d.union(saeulen.intersect(dock_form(1.0, DOCK_TOP - 1)).cut(platz))

    # Tasche mit Kodierrippe, Stifte, Magnete von unten
    tasche = huelle(TASCHE_LUFT).translate((0, -TASCHE_LUFT, 0))
    tasche = tasche.cut(box(NUT_X - NUT_B / 2 + 0.25, NUT_X + NUT_B / 2 - 0.25, NUT_Y + 0.8, 200, NUT_Z + 0.2, 20))
    weg = [cyl(x, Y1 - 1, KONTAKT_Z, 0.95, 9, "Y") for x in KONTAKTE]
    weg += [cyl(x, Y1 + DOCK_HAUT, KONTAKT_Z, MAGNET_D / 2 + 0.1, 9, "Y") for x in MAGNETE]
    weg += [cyl(x, Y1 + 1.2 if z < 9 else Y1 - 1, z, 0.8, 9, "Y") for x, z in PLATTE_LOECHER]
    d = cut(d, ins_dock(tasche), *(ins_dock(w) for w in weg), kabelkanal(6.8, 4.0, 28), *(cyl(x, y, 0, 1.25, 13) for x, y in BODEN_SCHRAUBEN))
    hinweis = "\u200a".join("USB-Kabel nur ohne Dock")    # gesperrt, damit die Stege zwischen den Buchstaben halten
    d = cut(d, bucht())
    text = cq.Workplane("XY", origin=(17.5, -10.5, DOCK_TOP - 0.4)).text(hinweis, 4.6, 5, kind="bold")
    return fertig(cut(d, text))


def dockboden():
    b = dock_form(DOCK_WAND + 0.2, 3.0)
    for s in (-1, 1):                                     # Rahmen für den Stahl
        x = 17.5 + s * STAHL_X
        w, l = STAHL[0] / 2 + 0.2, STAHL[1] / 2 + 0.2
        r = box(x - w - 1, x + w + 1, STAHL_Y - l - 1, STAHL_Y + l + 1, 2.9, 6).cut(box(x - w, x + w, STAHL_Y - l, STAHL_Y + l, 0, 9))
        b = b.union(r.intersect(dock_form(DOCK_WAND + 0.2, 8)))
    return fertig(cut(b, *(cyl(x, y, -1, 1.6, 9) for x, y in BODEN_SCHRAUBEN),
                      *(cone((x, y, -0.01), (0, 0, 1), 3.1, 1.6, 1.6) for x, y in BODEN_SCHRAUBEN),
                      *(cyl(x, y, -1, 5.25, 1.8) for x, y in FUESSE),
                      kabelkanal(6.8, 4.0, 28), box(10.7, 24.3, 34, 60, -1, 9), bucht(DOCK_WAND + 0.2)))


def dockeinbau():
    """Alles im Dock, was nicht gedruckt wird, in Dockkoordinaten."""
    b, t, h = STAHL
    return {"dockplatine": ins_dock(dockplatine()),
            **{f"stahl_{i}": box(17.5 + s * STAHL_X - b / 2, 17.5 + s * STAHL_X + b / 2, STAHL_Y - t / 2, STAHL_Y + t / 2, 3.05, 3.05 + h)
               for i, s in enumerate((-1, 1))},
            **{f"dockmagnet_{i}": ins_dock(cyl(x, Y1 + DOCK_HAUT, KONTAKT_Z, MAGNET_D / 2, MAGNET_T, "Y"))
               for i, x in enumerate(MAGNETE)},
            **{f"fuss_{i}": cyl(x, y, -1.2, 5.0, 2.0) for i, (x, y) in enumerate(FUESSE)}}


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    out = HERE / "export"
    out.mkdir(exist_ok=True)
    print(f"Gerät {X1 - X0:.1f} x {Y1 - Y0:.1f} x {Z1 - Z0:.1f} mm, Dock {DOCK_B:.0f} x {DOCK_T:.0f} x {DOCK_TOP:.0f} mm")
    for name, s in {**druckteile(), "dockschale": dockschale(), "dockboden": dockboden(), "scheibe": scheibe(), "lichtleiter": lichtleiter()}.items():
        s = fertig(s)
        for ext, opt in (("step", {}), ("stl", {"tolerance": 0.02, "angularTolerance": 0.2})):
            f = out / f"{name}.{ext}"
            cq.exporters.export(s, str(f), **opt)
            assert f.stat().st_size < 3e6, f"{f.name} ist über 3 MB"
        print(f"{name:14s} {s.val().Volume() / 1000:6.2f} cm³")


if __name__ == "__main__":
    main()
