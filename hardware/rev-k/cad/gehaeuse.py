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

# --- Zukaufteile, NICHT NACHGEMESSEN ---
LAUTSPRECHER = (15.0, 11.0, 3.5)             # [A] nur Platzhalter, Typ unbekannt: erst messen, dann drucken
LAUTSPRECHER_POS = (12.5, 10.5, 5.4)         # [F] Mitte x, Mitte y, Rückseite z (Fenster der Zusatzplatine)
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

# --- Außenmaß: aus der Bauraumstudie, oben 0,2 mehr, damit der Hebel 0,6 statt 0,4 versenkt liegt ---
E = br.envelope(br.build(V))
OBEN_PLUS = 0.2                              # [F]
X0, X1 = E[0]
Y0, Y1 = E[1][0] - OBEN_PLUS, E[1][1]
Z0, Z1 = E[2]
R_OBEN, R_UNTEN, R_KANTE = 4.0, 5.0, 3.0     # [F] mehr geht oben nicht: Ecke der Zusatzplatine

# --- Innenraum ---
XI0, XI1 = br.INNER_X[0] - br.GAP, br.INNER_X[1] + br.GAP
YI0, YI1 = -4.3, Y1 - br.WALL_SIDE
ZI0, ZI1 = Z0 + br.WALL_FRONT, Z1 - br.WALL_BACK
NAHT = 6.2                                   # [F] Trennebene Frontschale / Rückdeckel, knapp über dem Tastenfeld
SP = 0.15                                    # [F] Fügespiel je Seite, SLS PA12
ZP_VORN, ZP_HINTEN = V.db_z0, V.db_z0 + V.db_t       # Ebenen der Zusatzplatine

# --- Fenster und Scheibe ---
FENSTER_LUFT = 0.4                           # [F] je Seite um die aktive Fläche
SCHEIBE_T, SCHEIBE_RAND = 0.75, 2.4          # [F] PC 0,75 hartbeschichtet, Kleberand
KLEBER = 0.05                                # [A] Klebefilm

# --- Tasten: Mitte y, Länge, Mitte z, Breite. y folgt den Tastern der Zusatzplatine [S] ---
TASTEN = {"hoch": (11.3, 10.0, 2.0, 4.0), "runter": (24.6, 10.0, 2.0, 4.0), "rec": (48.7, 15.0, 2.3, 5.0)}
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
FUSS_Y = br.db_parts(V)["fussplatine"][2]
NUT_X, NUT_B, NUT_Y, NUT_Z = 34.3, 3.8, 72.0, 6.95   # [F] Kodiernut hinten rechts, Schraube im Nutgrund
SCHRAUBE = (NUT_X, 82.35)                    # [F] M2 x 8 Senkkopf, A2

# --- Dock ---
NEIGUNG = 15.0
DOCK_H = 22.0                                # Höhe der Kontaktmitte über dem Tisch, aus dock/README.md
DOCK_B, DOCK_T, DOCK_Y0, DOCK_TOP = 90.0, 86.0, -20.0, 31.0   # [F] Breite und Tiefe gegen Kippen, siehe pruefen.py
DOCK_WAND, DOCK_R = 2.4, 12.0
TASCHE_LUFT = 0.35                           # [F] Gerät zu Tasche je Seite
AUFLAGE = 5.8                                # dock/README.md: Gerät über Platinenoberseite
DOCK_HAUT = 0.6                              # [F] Wand über den Dockmagneten
STAHL = (15.0, 67.0, 25.0)                   # [F] Flachstahl 25 x 15, zwei Stücke zu 67 mm
STAHL_Y = 23.0                               # [F] Mitte der Stahlstücke
BUCHT_X, BUCHT_Y, BUCHT_Z = 13.0, 46.0, 22.0  # [F] Aussparung hinten, damit der USB-Stecker erreichbar bleibt
STAHL_X = 31.4                               # [F] Abstand der Stahlstücke von der Mitte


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
    b = b.edges("|Z").edges("<Y").fillet(R_OBEN + g).edges("|Z").edges(">Y").fillet(R_UNTEN + g)
    return b.faces("<Z or >Z").edges().fillet(R_KANTE + g)


def fenster(rand, z0, z1, r):
    x0, x1, y0, y1 = br.ACTIVE
    return rbox(x0 - rand, x1 + rand, y0 - rand, y1 + rand, z0, z1, r)


def taste_box(name, plus, x0, x1, r=None):
    y, l, z, w = TASTEN[name]
    h = w / 2 + plus
    return rbox(x0, x1, y - l / 2 - plus, y + l / 2 + plus, z - h, z + h, r or min(1.8 + plus, h - 0.05), "X")


# Auflagen der Zusatzplatine: y-Bereiche links und rechts, dazu Nut in der Seitenwand
LINKS = ((-3.5, 2.9), (8.3, 13.2), (37.3, 43.0))
RECHTS = ((-3.6, 0.2), (14.2, 21.6), (42.7, 46.2))
SCHUERZE = (("L", 19.5, 36.0), ("L", 47.0, 82.0), ("R", 59.0, 70.0))
RAST = (("L", 23.0, 32.0), ("L", 52.0, 60.0), ("L", 70.0, 78.0), ("R", 61.0, 68.0))
ZUNGEN = ((1.5, 8.5), (15.0, 22.0))
KNAUF = (3.0, 1.6, 4.5)                      # Breite, z von, z bis der Schieberkappe
KAPPE_FREI = 35.6                            # rechtes Ende der Auflagen, Platz für schräg gedrückte Kappen
LICHT_R = 0.75                               # Lichtleiter Ø 1,5
ECKE_FUSS = box(20, 33.2, FUSS_Y - 0.2, 95, -20, 20)      # Fußplatine, hier weicht der Schraubdom aus
KANAL = (27.25, 30.45)                       # Weg des Hebels beim Einsetzen der Zusatzplatine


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

    # Unterkante: Kragen um die Kontakte und Magnettaschen, dann T-Nuten für die Mill-Max 1944
    my = Y1 - MAGNET_HAUT - MAGNET_T
    s = fuse(s, box(10.4, 24.6, YI1 - 0.25, YI1 + 0.1, ZI0, NAHT),
             *(cyl(x, my, KONTAKT_Z, MAGNET_D / 2 + 0.85, YI1 - my + 0.1, "Y") for x in MAGNETE),
             cyl(*SCHRAUBE, ZI0 - 0.1, 1.75, 4.7 - ZI0 + 0.1).cut(ECKE_FUSS),
             box(SCHRAUBE[0], XI1 + 0.1, SCHRAUBE[1] - 0.5, SCHRAUBE[1] + 0.5, ZI0 - 0.1, 4.0))
    weg = []
    for x in KONTAKTE:
        for r, y0, y1 in ((1.3, YI1 - 1, Y1 - 0.70), (1.8, Y1 - 0.71, Y1 + 1)):
            weg += [cyl(x, y0, KONTAKT_Z, r, y1 - y0, "Y"), box(x - r, x + r, y0, y1, KONTAKT_Z, NAHT + 1)]
    weg += [box(x - 1.8, x + 1.8, Y1 - 0.9, Y1 + 1, 3.35, NAHT + 1) for x in KONTAKTE]
    weg += [cyl(x, my - 1, KONTAKT_Z, MAGNET_D / 2 + 0.1, MAGNET_T + 1, "Y") for x in MAGNETE]
    weg.append(cyl(*SCHRAUBE, ZI0 + 0.7, 0.8, 10))

    # Fenster mit Klebetasche für die Scheibe
    weg += [fenster(FENSTER_LUFT, Z0 - 1, ZI0 + 1, 0.8),
            fenster(SCHEIBE_RAND + SP, Z0 - 1, Z0 + SCHEIBE_T + KLEBER, 2.1)]

    # Rechte Kante: Schutzrand um REC, Steg zwischen HOCH und RUNTER
    steg = (TASTEN["hoch"][0] + TASTEN["runter"][0]) / 2
    s = fuse(s, taste_box("rec", KAPPE_LUFT + 0.8, X1 - 0.5, X1 + REC_RAND).faces(">X").edges().chamfer(0.35),
             rbox(X1 - 0.5, X1 + KAPPE_UEBER, steg - 0.6, steg + 0.6, 0.2, 3.8, 0.55, "X"))
    weg += tastenfeld()

    # Seitenwände: Nuten für den Träger, Falz und Rasten für den Deckel
    weg += [wand(q, y0 - SP, y1 + SP, -0.1, 0.9, -3.05, NAHT + 1)
            for q, y0, y1 in [("L", *r) for r in LINKS] + [("R", *RECHTS[0])]]
    weg += [wand(q, y0 - 0.2, y1 + 0.2, -0.1, 0.95, ZP_HINTEN - 0.05, NAHT + 1) for q, y0, y1 in SCHUERZE]
    weg += [wand(q, y0 - 0.3, y1 + 0.3, 0.5, 1.25, 4.55, 5.2) for q, y0, y1 in RAST]

    # Oberkante: USB-C, Mikrofon, Schieber, Schlitze für die Zungen des Deckels
    ux, uz = (BOARD["usb_c"][0] + BOARD["usb_c"][1]) / 2, (BOARD["usb_c"][4] + BOARD["usb_c"][5]) / 2
    kb, kz0, kz1 = KNAUF
    sx0, sx1 = HEBEL_X - kb / 2 - SP, HEBEL_X + HEBEL_WEG + kb / 2 + SP
    weg += [rbox(ux - 6.3, ux + 6.3, Y0 - 1, YI0 + 1, uz - 3.4, uz + 3.4, 3.0, "Y"),   # Stecker bis 12,35 x 6,5
            cyl(MIKRO[0] - 1.1, Y0 - 1, 0.2, 0.5, 3, "Y"),
            box(24.4, 33.3, YI0 - 0.6, YI0 + 0.1, kz0 - 0.5, kz1 + 0.55),
            box(sx0, sx1, Y0 - 1, YI0, kz0 - SP, kz1 + SP),
            mulde(sx0, sx1, kz0 - SP, kz1 + SP, 0.4, 0.4),
            box(*KANAL, Y0 - 1, YI0 + 0.1, kz1, NAHT + 1),
            *(box(a - 0.2, b + 0.2, YI0 - 0.75, YI0 + 0.1, 4.4, 5.4) for a, b in ZUNGEN),
            *(cyl(x, y, -0.3, 2.1, 20) for x, y in LOECHER[:2])]            # Köpfe der Platinenschrauben

    # Linke Kante: Nadellöcher PWR und BOOT, Schlitz microSD mit Griffmulde
    for k in ("taster_pwr", "taster_boot"):
        y, z = (BOARD[k][2] + BOARD[k][3]) / 2, 1.65
        weg += [cyl(X0 - 1, y, z, 0.65, 3.2, "X"), cone((X0 - 0.01, y, z), (1, 0, 0), 1.2, 0.65, 0.55)]
    sd = (cq.Workplane("YZ", origin=(X0 + 1.1, 28.75, 0.92)).rect(13.4, 2.1)
          .workplane(offset=-1.1).rect(15.6, 4.3).loft())
    return fertig(cut(s, *weg, sd, box(X0 - 1, XI0 + 1, 22.05, 35.45, -0.13, 1.97)))


def deckel():
    d = huelle().intersect(box(-50, 90, -50, 150, NAHT, 50))
    d = d.cut(box(XI0, XI1, YI0, YI1, 0, ZI1).edges("|Z").fillet(0.8))
    o = ZI1 + 0.05                                        # Rippen greifen 0,05 in die Decke
    zp = ZP_HINTEN + 0.2                                  # Schaumband auf den Rippen füllt die Luft zur Zusatzplatine

    # Falz mit Rasten, Zungen in der Oberkante
    zu = [wand(q, y0, y1, 0.05, 0.8, zp - 0.1, NAHT + 0.1) for q, y0, y1 in SCHUERZE]
    for q, y0, y1 in RAST:
        s, x = (-1, XI0 - 0.8) if q == "L" else (1, XI1 + 0.8)
        zu.append(cq.Workplane("XZ", origin=(0, y1, 0)).polyline(
            [(x - s * 0.1, 4.55), (x + s * 0.3, 4.8), (x + s * 0.3, 4.95), (x - s * 0.1, 5.15)]).close().extrude(y1 - y0))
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

    # Verschlüsse der nach hinten offenen Nuten: Kontakte und Hebel
    t = [box(x - 1.15, x + 1.15, YI1 - 0.15, Y1 - 0.75, 3.5, NAHT + 0.1) for x in KONTAKTE]
    t += [box(x - 1.65, x + 1.65, Y1 - 0.75, Y1, 3.5, NAHT + 0.1) for x in KONTAKTE]
    t += [box(KANAL[0] + SP, KANAL[1] - SP, Y0 - 1, YI0 - 0.65, KNAUF[2] + 0.15, NAHT + 0.1),
          box(KANAL[0] + SP, KANAL[1] - SP, Y0 - 1, YI0 - 0.1, KNAUF[2] + 0.55, NAHT + 0.1)]
    h = huelle()
    zu += [q.intersect(h) for q in t]

    # Kodiernut: greift nur in richtiger Lage über die Rippe im Dock
    n = NUT_B / 2
    ecke = rbox(-9, XI1 - SP, -9, YI1 - SP, 0, 20, 0.9)    # Innenecke der Frontschale ist gerundet
    zu += [q.intersect(ecke) for q in (box(31.2, 50, NUT_Y - 1.1, 99, NUT_Z - 1.2, o), cyl(*SCHRAUBE, 4.85, 1.9, 2).cut(ECKE_FUSS))]
    zu.append(box(31.2, XI1 + 0.1, NUT_Y - 1.1, YI1 + 0.1, NAHT + 0.05, o))
    weg = [rbox(NUT_X - n, NUT_X + n, NUT_Y, Y1 + 5, NUT_Z, 20, 1.5), cyl(*SCHRAUBE, 0, 1.1, 20),
           cyl(*SCHRAUBE, NUT_Z, 2.0, 5), cone((*SCHRAUBE, NUT_Z + 0.01), (0, 0, -1), 2.0, 1.1, 0.9)]

    # Öse: zwei Löcher mit Steg, Bodenplatte innen dicht
    zu.append(box(0.1, 8.5, -2.7, 1.3, 4.55, o))
    weg += [box(1.0, 7.6, -1.8, 0.4, 5.35, NUT_Z), *(rbox(a, a + 2.0, -1.8, 0.4, 5.35, 20, 0.6) for a in (1.0, 5.6))]

    # Schallschlitze und Kerbe zum Aufhebeln
    lx, ly, _ = LAUTSPRECHER_POS
    weg += [rbox(lx + i * 2.4 - 0.6, lx + i * 2.4 + 0.6, ly - 4, ly + 4, 5, 20, 0.55) for i in range(-2, 3)]
    d = fertig(cut(fuse(d, *zu), *weg, box(2, 9, Y1 - 1.0, Y1 + 1, NAHT - 1, NAHT + 0.8)))
    return d.edges(cq.selectors.BoxSelector((0.5, -2.2, Z1 - 0.05), (8.1, 0.8, Z1 + 0.05))).fillet(0.4)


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
    return fertig(cut(t, *(cyl(x, y, ZI0 + 0.8, 0.8, 9) for x, y in LOECHER[:2])))


def taste(name):
    y, l, z, _ = TASTEN[name]
    aussen = X1 + KAPPE_UEBER
    k = taste_box(name, 0, BUND_X0, aussen).faces(">X").edges().fillet(0.45)
    k = k.union(taste_box(name, BUND, BUND_X0, BUND_X1))
    if name == "hoch":                                    # ein Punkt
        k = k.union(cyl(aussen - 0.5, y, z, 0.9, 0.9, "X").faces(">X").edges().fillet(0.35))
    if name == "rec":                                     # Mulde, Querrillen, Bohrung für den Lichtleiter
        r = 60.0
        k = k.cut(cyl(aussen - 0.3 + r, y, z - 5, r, 10)).cut(cyl(XI1, LED[1], LED[2], LICHT_R + 0.05, 5, "X"))
        k = fertig(cut(k, *(cyl(aussen - 0.12, y + i * 1.5 - 0.6, z - 1.6, 0.4, 3.2) for i in range(-3, 4))))
    return k


def lichtleiter():
    return cyl(LED[0] + 0.55, LED[1], LED[2], LICHT_R, X1 + KAPPE_UEBER - 0.15 - LED[0] - 0.55, "X")


def membran(*namen):
    """Silikon 0,2 von innen über Bund und Wand geklebt; bei REC mit Loch für den Lichtleiter."""
    m = 1.0 + BUND - 0.1
    y0 = min(TASTEN[n][0] - TASTEN[n][1] / 2 for n in namen) - m
    y1 = max(TASTEN[n][0] + TASTEN[n][1] / 2 for n in namen) + m
    _, _, z, w = TASTEN[namen[0]]
    s = box(MEMBRAN_X, BUND_X0, y0, y1, z - w / 2 - m, NAHT - 0.15)
    return s.cut(cyl(XI1, LED[1], LED[2], 1.1, 5, "X"))


def schieberkappe(aus=False):
    b, z0, z1 = KNAUF
    x = HEBEL_X + (HEBEL_WEG if aus else 0)
    k = box(x - 3.5, x + 3.5, YI0 - 0.45, YI0 + 0.15, z0 - 0.35, z1 + 0.4)
    k = k.cut(box(x - 9, x + 9, YI0 - 0.05, 0, 0, 1.5))    # Platz für den Kopf der Platinenschraube
    k = k.union(box(x - b / 2, x + b / 2, HEBEL_Y, YI0, z0, z1).faces("<Y").edges("|Z").chamfer(0.25))
    return k.cut(box(x - 0.8, x + 0.8, -9, 0, 2.2, 9))


def scheibe():
    return fenster(SCHEIBE_RAND, Z0, Z0 + SCHEIBE_T, 2.0)


def druckteile():
    return {"frontschale": frontschale(), "rueckdeckel": deckel(), "traeger": traeger(),
            "taste_hoch": taste("hoch"), "taste_runter": taste("runter"), "taste_rec": taste("rec"),
            "schieberkappe": schieberkappe()}


def zuschnitte():
    """Keine Druckteile: Scheibe, Lichtleiter, Membranen, Schaum."""
    x0, x1, y0, y1, z0, _ = br.DISPLAY["display"]
    lx, ly, lz = LAUTSPRECHER_POS
    l, w, _ = LAUTSPRECHER
    return {
        "scheibe": scheibe(), "lichtleiter": lichtleiter(),
        "membran_hoch_runter": membran("hoch", "runter"), "membran_rec": membran("rec"),
        "schaum_display": box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, ZI0, z0).cut(fenster(1.0, -9, 9, 0.8)),
        "schaum_mikrofon": box(24.6, 27.8, YI0 + 0.6, -1.0, 1.0, 2.1).cut(box(25.2, 27.0, -9, -1.9, -9, 9)),
        "schaum_lautsprecher": box(lx - l / 2, lx + l / 2, ly - w / 2, ly + w / 2, lz, ZI1).cut(
            box(lx - l / 2 + 1.2, lx + l / 2 - 1.2, ly - w / 2 + 1.2, ly + w / 2 - 1.2, -9, 9)),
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
        "deckelschraube": senkschraube(*SCHRAUBE, NUT_Z, 8.0),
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
    block = box(X0 - 2.6, X1 + 2.6, 55, boden, Z0 - 2.6, Z1 + 2.6)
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
