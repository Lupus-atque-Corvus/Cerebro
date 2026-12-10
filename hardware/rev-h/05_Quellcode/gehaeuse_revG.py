"""Cerebro Rev G: Ladekontakte an der Unterkante (links/rechts der USB-C-Buchse), Ladeschale als 45-Grad-Keil mit
Anschlag, Kordel an den oberen Ecken. Koordinaten: X = Xf, Y = Yf, Z = -D (Geraetesystem).
Tisch-System (Dock): X, u = oben (Y_t), f = nach vorn zum Nutzer (Z_t). Drehung Tisch -> Geraet: um X um +ALPHA.
"""
import json, math, copy
import cadquery as cq
import gehaeuse_revC as C
import gehaeuse_revE as E
import gehaeuse_revD as Dd
import gehaeuse_revF as F
from gehaeuse_revB import cyl_x, cyl_y, cyl_z, box, rrect, z, HOLES
from gehaeuse_revC import (OUT_X0, OUT_X1, OUT_Y0, OUT_Y1, IN_X0, IN_X1, IN_Y0, IN_Y1, D_BACK_IN, D_BACK_OUT,
                           D_PCB_B, R_OUT)

ALPHA = 45.0
CA, SA = math.cos(math.radians(ALPHA)), math.sin(math.radians(ALPHA))

# ---------------- Geraet: Ladekontakte unten ----------------
CX = 17.02                                    # Mitte USB-C
CONT = {"MINUS": CX - 8.89, "PLUS": CX + 8.89}  # Abstand 17,78 = 7 x 2,54 (Lochraster im Dock)
CD = 8.6                                      # Tiefe D der Kontakte (Frontschale, vor der Trennfuge D 10,0)
TGT = F.TGT                                   # hole 1,42, head 2,6 x 0,4, shank 2,6
MAGX = (8.1, 11.3, 22.7, 25.9)                 # 4 Magnete Ø3 x 2 im Rueckdeckel
MAGD = 13.2
MAG_DIA, MAG_H = 3.0, 2.0
DRIVER_G = (11.0, 16.0, 1.8, 5.6, 11.6, 13.6)  # Treiberpaket auf der Rueckwand-Innenseite
DIODE_G = (19.0, 22.0, 4.0, 5.6, 12.5, 13.6)
VBUS_TAP = F.VBUS_TAP
GND_TAP = F.GND_TAP

# Kordel: zwei Oesen oben links/rechts
LYT_Y, LYT_D, LYT_DIA = 49.6, 13.0, 1.8
LY_X = (0.6, 34.0)                            # Eintritt oben
LY_BLOCK = 3.3


def target(x):
    head = cyl_y(x, CD, OUT_Y0, OUT_Y0 + TGT["head_h"], TGT["head"])
    shank = cyl_y(x, CD, OUT_Y0 + TGT["head_h"] - 0.01, OUT_Y0 + TGT["head_h"] + TGT["shank"], TGT["hole"])
    return head.union(shank)


def magnet_dev(x):
    return cyl_y(x, MAGD, OUT_Y0 + 0.6, OUT_Y0 + 0.6 + MAG_H, MAG_DIA)


def driver_g():
    x0, x1, y0, y1, d0, d1 = DRIVER_G
    return box(x0, x1, y0, y1, d0, d1).edges("|Z").fillet(0.6)


def diode_g():
    x0, x1, y0, y1, d0, d1 = DIODE_G
    return box(x0, x1, y0, y1, d0, d1)


def _pocket_ring(b, wall, notch_x=None):
    x0, x1, y0, y1, d0, d1 = b
    r = box(x0 - wall, x1 + wall, y0 - wall, y1 + wall, d0, D_BACK_IN + 0.01).cut(
        box(x0 - 0.05, x1 + 0.05, y0 - 0.05, y1 + 0.05, d0 - 1, D_BACK_IN + 1))
    ym = (y0 + y1) / 2
    for xx in (x0 - wall, x1):
        r = r.cut(box(xx - 0.01, xx + wall + 0.01, ym - 0.5, ym + 0.5, d0 - 1, D_BACK_IN + 1))
    return r


def front_shell_g():
    s = E.front_shell()
    for h in F.holders()[1:]:                 # Elektronikschale entfaellt (Treiber/Diode wandern an die Rueckwand)
        s = s.union(h)
    for x in CONT.values():
        s = s.union(cyl_y(x, CD, IN_Y0 - 0.01, IN_Y0 + 1.0, 3.0))          # Epoxid-Kragen innen
        s = s.cut(cyl_y(x, CD, OUT_Y0 - 1, IN_Y0 + 1.1, TGT["hole"]))
        s = s.cut(cyl_y(x, CD, OUT_Y0 - 1, OUT_Y0 + TGT["head_h"], TGT["head"] + 0.1))
    return s


def back_cover_g():
    c = E.back_cover()
    # Magnete: Taschen mit Haut 0,6 aussen, innen Boss
    for x in MAGX:
        c = c.union(cyl_y(x, MAGD, IN_Y0 - 0.01, IN_Y0 + 1.0, 4.6))
    c = c.cut(box(-6, 44, -6, 6, D_BACK_OUT, D_BACK_OUT + 2.0))
    for (x, y) in HOLES:                      # Schraubenloecher nach den Bossen erneut freischneiden
        c = c.cut(cyl_z(x, y, D_PCB_B, D_BACK_OUT + 0.1, 2.4))
    for x in MAGX:
        c = c.cut(cyl_y(x, MAGD, OUT_Y0 + 0.6, IN_Y0 + 1.1, MAG_DIA + 0.15))
    # Halter Treiber / Diode (Rahmen auf der Rueckwand-Innenseite)
    c = c.union(_pocket_ring(DRIVER_G, 0.7)).union(_pocket_ring(DIODE_G, 0.6))
    # Kordeloesen oben links und rechts: Eckblock, Winkelkanal Eintritt oben, Austritt seitlich, Knotensenkung
    for i, cx in enumerate(LY_X):
        if i == 0:
            c = c.union(box(IN_X0 - 0.01, IN_X0 + LY_BLOCK, 46.6, IN_Y1 + 0.01, 11.6, D_BACK_IN + 0.01))
        else:
            c = c.union(box(IN_X1 - LY_BLOCK, IN_X1 + 0.01, 46.6, IN_Y1 + 0.01, 11.6, D_BACK_IN + 0.01))
    for i, cx in enumerate(LY_X):
        c = c.cut(cyl_y(cx, LYT_D, LYT_Y, OUT_Y1 + 1.0, LYT_DIA))
        if i == 0:
            c = c.cut(cyl_x(LYT_Y, LYT_D, OUT_X0 - 1.0, cx + 0.9, LYT_DIA))
            c = c.cut(cyl_x(LYT_Y, LYT_D, OUT_X0 - 1.0, OUT_X0 + 0.9, 3.4))
        else:
            c = c.cut(cyl_x(LYT_Y, LYT_D, cx - 0.9, OUT_X1 + 1.0, LYT_DIA))
            c = c.cut(cyl_x(LYT_Y, LYT_D, OUT_X1 - 0.9, OUT_X1 + 1.0, 3.4))
        # Einfuehrfase oben
        c = c.cut(cq.Workplane("XZ", origin=(cx, OUT_Y1 - 0.6, z(LYT_D))).circle(LYT_DIA / 2).workplane(offset=-0.8)
                  .circle(LYT_DIA / 2 + 0.6).loft())
    return c


# ---------------- Ladeschale: 45-Grad-Keil ----------------
D0 = D_BACK_OUT
Y_FACE = OUT_Y0                               # Anschlagflaeche = Unterseite des Geraets
LT, HL = 9.0, 9.0                             # Ansatz: Dicke (Y) und Hoehe ueber der Rampe (Z)
Y_LOW = Y_FACE - LT
Z_LTOP = -D0 + HL                             # D 6,6 (Mikrofonloch D 5,7 bleibt frei)
Y_TOP = 40.0                                  # Rampe endet hier, Gehaeuse ragt darueber
U_BASE = -20.0
CLR = 0.4
CHEEK_IN = 2.2                                # Backeninnenkante vor den Tastenkoepfen (1,6 + 0,6)
DX0, DX1 = OUT_X0 - CHEEK_IN - 4.0, OUT_X1 + CHEEK_IN + 4.0
WD = 1.6                                      # Wandstaerke Keil
PLATE_T = 3.0
RAIL_H = 6.0
LID_T = 2.0
BOARD_Y = (Y_FACE - 4.5, Y_FACE - 4.5 - 1.6)  # Platine Oberseite / Unterseite (Federkontakt 0,5 mm vorgespannt)
POGO = dict(barrel=3.2, plunger=1.067, body=1.5, tail=1.75)


def to_tab(Y, Zc):
    return (CA * Y + SA * Zc, -SA * Y + CA * Zc)        # (u, f)


def to_dev(u, f):
    return (CA * u - SA * f, SA * u + CA * f)           # (Y, Z)


_p2 = (Y_LOW, Z_LTOP)
_u2, F_FRONT = to_tab(*_p2)
_p5 = (Y_TOP, -D0)
_u5, F_BACK = to_tab(*_p5)
PTS = [(Y_FACE, Z_LTOP), _p2, to_dev(U_BASE, F_FRONT), to_dev(U_BASE, F_BACK), _p5, (Y_FACE, -D0)]


def tab(shape):
    """Tisch-System -> Geraetesystem."""
    return shape.rotate((0, 0, 0), (1, 0, 0), ALPHA)


def dev2tab(shape):
    return shape.rotate((0, 0, 0), (1, 0, 0), -ALPHA)


def tbox(x0, x1, u0, u1, f0, f1):
    return tab(cq.Workplane("XY").box(x1 - x0, u1 - u0, f1 - f0, centered=False).translate((x0, u0, f0)))


def _prism(pts, x0, x1):
    return cq.Workplane("YZ", origin=(x0, 0, 0)).polyline(pts).close().extrude(x1 - x0)


JACK_U = U_BASE + LID_T + 1.0 + 1.0 + 1.58           # Mitte Buchse (Tisch-System)
PCB_F = (F_BACK + 1.9, F_BACK + 11.9)
PCB_U = (U_BASE + LID_T + 1.0, U_BASE + LID_T + 2.0)


def dock_body():
    b = _prism(PTS, DX0, DX1)
    try:
        b = b.edges("|X").fillet(2.0)
    except Exception as e:
        print("fillet outer", e)
    # Backen
    ch = [(Y_FACE, -D0 - 0.01), (Y_TOP - 2.0, -D0 - 0.01), (Y_TOP - 14.0, -D0 + RAIL_H), (Y_FACE, -D0 + RAIL_H)]
    for (a, bb) in ((DX0, OUT_X0 - CHEEK_IN), (OUT_X1 + CHEEK_IN, DX1)):
        k = _prism(ch, a, bb)
        try:
            k = k.edges("|X").fillet(1.2)
        except Exception as e:
            print("fillet cheek", e)
        b = b.union(k)
    # Hohlraum + Bodenoeffnung
    cav = cq.Workplane("YZ", origin=(DX0 + WD, 0, 0)).polyline(PTS).close().offset2D(-WD, "intersection").extrude(DX1 - DX0 - 2 * WD)
    b = b.cut(cav)
    b = b.cut(tbox(DX0 + WD, DX1 - WD, U_BASE - 1.0, U_BASE + WD + 0.5, F_BACK + WD, F_FRONT - WD))
    # Entlastung: Innenradius der Rampen-Ecke wuerde den Geraeterand fuellen
    b = b.cut(box(OUT_X0 - CHEEK_IN, OUT_X1 + CHEEK_IN, Y_FACE, Y_FACE + 2.6, D0 - 2.6, D0))
    # Anschlagplatte (Magnete, Federkontakte)
    b = b.union(box(DX0 + WD, DX1 - WD, Y_FACE - PLATE_T, Y_FACE, D0 - HL - 0.0, D0))
    for x in CONT.values():
        b = b.cut(cyl_y(x, CD, Y_FACE - PLATE_T - 0.05, Y_FACE + 0.5, 1.6))
    for x in MAGX:
        b = b.cut(cyl_y(x, MAGD, Y_FACE - PLATE_T - 0.05, Y_FACE - 0.6, MAG_DIA + 0.15))
    # Tasche fuer Federkontakt-Platine (Vorderwand 1,1 mm)
    b = b.cut(box(4.9, 29.1, Y_FACE - 6.6, Y_FACE - PLATE_T - 0.01, 7.7, 12.9))
    # Filzpad-Vertiefung in der Rampe
    b = b.cut(box(2.0, 32.6, 3.0, 36.0, D0, D0 + 0.8))
    # Zierfuge in der Vorderschraege
    b = b.cut(box(DX0 + 6.0, DX1 - 6.0, Y_FACE - 6.0, Y_FACE - 5.4, D0 - HL - 0.01, D0 - HL + 0.5))
    # Griffkerbe oben in den Backen (Daumen)
    # USB-C-Ausschnitt hinten (Tisch-System) mit Fase
    jx0, jx1 = CX + 0.28 - 4.7, CX + 0.28 + 4.7
    jc = JACK_U
    cut = (cq.Workplane("XY").box(9.4, 3.6, 3.0, centered=(True, True, False)).translate((CX + 0.28, jc, F_BACK - 1.0))
           .edges("|Z").fillet(1.5))
    b = b.cut(tab(cut))
    # Schriftzug vorn
    try:
        t = (cq.Workplane("XY", origin=(DX0 + (DX1 - DX0) / 2, (U_BASE + _u2) / 2 - 1.2, F_FRONT + 0.01))
             .text("CEREBRO", 3.4, -0.5, kind="bold", halign="center", valign="center"))
        b = b.cut(tab(t))
    except Exception as e:
        print("text", e)
    # Schraubposten (Tisch-System) fuer den Bodendeckel
    for (xx, ff) in LID_POSTS:
        post = cq.Workplane("XZ", origin=(xx, U_BASE + LID_T, ff)).circle(3.0).extrude(-6.0)
        pilot = cq.Workplane("XZ", origin=(xx, U_BASE + LID_T, ff)).circle(0.85).extrude(-5.5)
        b = b.union(tab(post.cut(pilot)))
    return b


LID_POSTS = [(DX0 + WD + 2.4, F_BACK + WD + 2.4), (DX1 - WD - 2.4, F_BACK + WD + 2.4),
             (DX0 + WD + 2.4, F_FRONT - WD - 2.4), (DX1 - WD - 2.4, F_FRONT - WD - 2.4)]


def dock_lid():
    x0, x1 = DX0 + WD + 0.15, DX1 - WD - 0.15
    f0, f1 = F_BACK + WD + 0.15, F_FRONT - WD - 0.15
    lid = cq.Workplane("XY").box(x1 - x0, LID_T, f1 - f0, centered=False).translate((x0, U_BASE, f0))
    for (xx, ff) in LID_POSTS:
        lid = lid.cut(cq.Workplane("XZ", origin=(xx, U_BASE - 0.1, ff)).circle(1.1).extrude(-LID_T - 0.2))
        lid = lid.cut(cq.Workplane("XZ", origin=(xx, U_BASE - 0.1, ff)).circle(2.0).workplane(offset=-1.0).circle(1.1).loft())
    # Fuesse (Silikon Ø8 x 0,8)
    for (xx, ff) in ((x0 + 6, f0 + 6), (x1 - 6, f0 + 6), (x0 + 6, f1 - 6), (x1 - 6, f1 - 6)):
        lid = lid.cut(cq.Workplane("XZ", origin=(xx, U_BASE - 0.1, ff)).circle(4.0).extrude(-0.9))
    # Auflage fuer USB-C-Platine: 2 Schienen + Anschlaege
    px0, px1 = CX + 0.28 - 6.5, CX + 0.28 + 6.5
    top = U_BASE + LID_T
    for xa in (px0 + 0.4, px1 - 1.4):
        lid = lid.union(cq.Workplane("XY").box(1.0, 1.0, PCB_F[1] - PCB_F[0] - 1.0, centered=False).translate((xa, top - 0.01, PCB_F[0] + 0.5)))
    for xa in (px0 - 0.8, px1):
        lid = lid.union(cq.Workplane("XY").box(0.8, 2.2, PCB_F[1] - PCB_F[0], centered=False).translate((xa, top - 0.01, PCB_F[0])))
    lid = lid.union(cq.Workplane("XY").box(px1 - px0 + 1.6, 1.8, 0.8, centered=False).translate((px0 - 0.8, top - 0.01, PCB_F[1])))
    return tab(lid)


def usb_breakout():
    pcb = cq.Workplane("XY").box(13.0, PCB_U[1] - PCB_U[0], PCB_F[1] - PCB_F[0], centered=False).translate((CX + 0.28 - 6.5, PCB_U[0], PCB_F[0]))
    jack = cq.Workplane("XY").box(8.94, 3.16, 7.3, centered=False).edges("|Z").fillet(1.3).translate((CX + 0.28 - 4.47, PCB_U[1], F_BACK))
    return tab(pcb.union(jack))


def pogo(x):
    sh = BOARD_Y[0]
    barrel = cyl_y(x, CD, sh, sh + POGO["barrel"], POGO["body"])
    plunger = cyl_y(x, CD, sh + POGO["barrel"] - 0.01, Y_FACE, POGO["plunger"]).faces(">Y").edges().fillet(0.3)
    tail = cyl_y(x, CD, BOARD_Y[1] - 0.2, sh + 0.01, 0.45)
    return barrel.union(plunger).union(tail)


def magnet_dock(x):
    return cyl_y(x, MAGD, Y_FACE - 0.6 - MAG_H, Y_FACE - 0.6, MAG_DIA)


def dock_board():
    b = box(5.5, 28.5, BOARD_Y[1], BOARD_Y[0], 7.9, 12.5)
    for x in CONT.values():
        b = b.cut(cyl_y(x, CD, BOARD_Y[1] - 1, BOARD_Y[0] + 1, 1.0))
    return b


def ptc():
    return box(14.0, 17.2, BOARD_Y[1] - 1.0, BOARD_Y[1], 10.0, 11.6)


# ---------------- Verkabelung ----------------
T0 = (CONT["PLUS"], CD, 0)
dev_wires = [
    {"name": "Ladekontakt + (rechts) → Schottky B5819W (Anode)", "col": "#e3312b",
     "pts": [[CONT["PLUS"], 0.55, CD, "f"], [CONT["PLUS"] - 0.3, 2.0, 9.8, "k"], [24.0, 3.2, 11.0, "k"], [20.8, 3.8, 12.0, "k"], [19.5, 4.8, 12.45, "k"]]},
    {"name": "Schottky (Kathode) → VBUS hinter USB-C [Lötpunkt prüfen]", "col": "#e3312b",
     "pts": [[21.6, 4.8, 12.45, "k"], [22.0, 6.0, 10.4, "p"], [21.8, 6.9, 7.2, "p"], [VBUS_TAP[0], 7.7, 5.2, "p"], [VBUS_TAP[0], VBUS_TAP[1] + 0.1, VBUS_TAP[2] + 0.2, "p"]]},
    {"name": "Ladekontakt − (links) → GND (USB-C-Blechgehäuse)", "col": "#151515",
     "pts": [[CONT["MINUS"], 0.55, CD, "f"], [CONT["MINUS"] + 1.0, 1.6, 8.0, "f"], [11.0, 2.2, 7.6, "p"], [15.0, 3.0, 7.2, "p"], [19.0, 3.6, 6.7, "p"], [GND_TAP[0], GND_TAP[1], GND_TAP[2] + 0.15, "p"]]},
]
CORD = [
    {"name": "Kordel Ø1,2: links, Stoppknoten in der Senkung am Austritt", "col": "#2a2c30",
     "pts": [[OUT_X0 - 1.2, LYT_Y, LYT_D, "k"], [LY_X[0] - 0.3, LYT_Y, LYT_D, "k"], [LY_X[0], LYT_Y + 1.2, LYT_D, "k"], [LY_X[0], OUT_Y1 + 1.0, LYT_D, "k"], [LY_X[0] + 3.5, OUT_Y1 + 8.0, LYT_D, "k"], [17.3, OUT_Y1 + 26.0, LYT_D, "k"]]},
    {"name": "Kordel Ø1,2: rechts", "col": "#2a2c30",
     "pts": [[OUT_X1 + 1.2, LYT_Y, LYT_D, "k"], [LY_X[1] + 0.3, LYT_Y, LYT_D, "k"], [LY_X[1], LYT_Y + 1.2, LYT_D, "k"], [LY_X[1], OUT_Y1 + 1.0, LYT_D, "k"], [LY_X[1] - 3.5, OUT_Y1 + 8.0, LYT_D, "k"], [17.3, OUT_Y1 + 26.0, LYT_D, "k"]]},
]


def _dd(u, f, X):
    Y, Zc = to_dev(u, f)
    return [X, Y, -Zc, "d"]


_PX = CX + 0.28
_pad_u, _pad_f = PCB_U[1] + 0.05, PCB_F[1] - 0.6
dock_wires = [
    {"name": "Dock: USB-C VBUS → PTC 0,5 A", "col": "#e3312b",
     "pts": [_dd(_pad_u, _pad_f, _PX + 2.5), _dd(_pad_u + 0.9, -24.0, _PX + 2.3), _dd(U_BASE + 3.3, -12.0, 17.6), _dd(U_BASE + 3.2, -6.5, 17.2),
             [16.9, BOARD_Y[1] - 0.55, 11.6, "d"]]},
    {"name": "Dock: PTC → Federkontakt + (rechts)", "col": "#e3312b",
     "pts": [[14.4, BOARD_Y[1] - 0.55, 10.1, "d"], [20.0, BOARD_Y[1] - 0.65, 9.5, "d"], [25.4, BOARD_Y[1] - 0.5, 9.0, "d"], [CONT["PLUS"], BOARD_Y[1] - 0.2, CD + 0.1, "d"]]},
    {"name": "Dock: USB-C GND → Federkontakt − (links)", "col": "#151515",
     "pts": [_dd(_pad_u, _pad_f, _PX - 2.5), _dd(_pad_u + 0.9, -24.0, _PX - 3.8), _dd(U_BASE + 3.3, -12.0, 11.5), _dd(U_BASE + 3.2, -6.5, 9.6),
             [10.2, BOARD_Y[1] - 0.6, 11.5, "d"], [CONT["MINUS"] + 0.3, BOARD_Y[1] - 0.3, CD + 0.5, "d"], [CONT["MINUS"], BOARD_Y[1] - 0.2, CD + 0.05, "d"]]},
]

BOM_G = [
    ["Zielkontakt Gerät (2x, Unterkante)", "Mill-Max 3024-0-00-15-00-00-03-0", "flach, Lötkelch bis AWG22, Einpressen in Bohrung 1,422 mm, Gold; Abstand 17,78 mm", "Mill-Max / DigiKey / Mouser"],
    ["Alternative Zielkontakt", "Mill-Max 1954-0-00-15-00-00-03-0", "flach, Einpressen in 1,422 mm", "Mill-Max / DigiKey"],
    ["Federkontakt Dock (2x)", "Mill-Max 0906-2-15-20-75-14-11-0", "Ø1,5, Länge 6,25, Hub max. 1,4 (Vorspannung 0,5), Gold", "DigiKey"],
    ["Magnete (4x Gerät, 4x Dock)", "NdFeB-Scheibe Ø3 × 2 mm, N52", "Gerät: Rückdeckel-Unterwand D 13,2; Dock: Anschlagplatte, alle gleich gepolt", "z. B. supermagnete.de S-03-02-N"],
    ["Schottky-Diode", "B5819W (SOD-123, 1 A, 40 V)", "Ladekontakt + → VBUS; verhindert 5 V an den offenen Kontakten", ""],
    ["Dock: USB-C-Buchse", "USB-C-Breakout mit 5,1-kΩ-Widerständen an CC1/CC2", "sonst liefern C-auf-C-Netzteile keine 5 V", ""],
    ["Dock: Sicherung", "PTC 0,5 A Haltestrom (1206)", "auf der Federkontakt-Platine", ""],
    ["Dock: Lochraster", "Stück 23 × 4,6 mm, Raster 2,54", "Federkontakte im Abstand 17,78 (7 Raster)", ""],
    ["Dock: Deckelschrauben (4x)", "M2 × 8 Senkkopf, selbstschneidend", "in Pilotbohrungen Ø1,7 der Posten", ""],
    ["Dock: Füße (4x)", "Silikon-Fuß Ø8 × 0,8, selbstklebend", "in Vertiefungen im Bodendeckel", ""],
    ["Dock: Filz (1x)", "Filz 0,8 mm, 30,6 × 33 mm", "in die Rampe kleben, schützt den Geräterücken", ""],
    ["Kordel", "Kordel Ø1,0 bis 1,5 mm, Sicherheitsverschluss (Breakaway)", "zwei Enden an den oberen Ecken, Stoppknoten in der Senkung", ""],
]


def wires_g():
    W = F.wires_f()
    byname = {w["name"]: w for w in W}
    for k in [k for k in byname if k.startswith("Ladekontakt") or k.startswith("Schottky")]:
        W.remove(byname[k])
    byname = {w["name"]: w for w in W}
    ARM_D = F.ARM_D
    RC_D = F.RC_D
    byname["GND → Treiber → Taster REC"]["pts"] = [E.P("GND"), [5.37, 23.64, 5.6, "p"], [7.0, 22.4, 8.0, "p"], [6.8, 16.0, 9.2, "p"],
        [6.8, 14.0, ARM_D, "p"], [7.4, 9.0, 10.6, "p"], [8.4, 6.8, 11.0, "p"], [11.4, 5.9, 11.4, "p"], [11.9, 5.4, 11.55, "p"],
        [15.6, 5.4, 11.55, "p"], [18.0, 6.5, 10.8, "p"], [31.0, 6.1, 10.2, "p"], [32.6, 9.0, RC_D, "p"], [32.6, 12.0, RC_D, "p"],
        [32.6, 19.5, RC_D, "p"], [32.6, 23.0, RC_D, "p"], [33.2, 26.6, 9.4, "p"]]
    byname["GPIO44 → Gate (Treiber)"]["pts"] = [E.P("GPIO44"), [5.37, 16.02, 5.4, "p"], [7.6, 15.6, 8.6, "p"], [7.6, 14.0, ARM_D, "p"],
        [7.8, 9.0, 9.8, "p"], [8.8, 6.0, 10.8, "p"], [11.0, 4.0, 11.4, "p"], [11.9, 3.2, 11.55, "p"]]
    mx, my = Dd.MOTOR["x"], Dd.MOTOR["y"]
    byname["Treiber Drain → Motor −"]["pts"] = [[14.6, 2.6, 11.55, "p"], [13.0, 1.4, 11.2, "p"], [9.8, 2.4, 11.2, "p"], [8.4, 6.0, 11.4, "p"],
        [8.6, 9.0, 11.8, "p"], [8.6, 16.0, 12.0, "c"], [mx + 3.04, my - 3.04, 12.3, "c"]]
    return W + dev_wires


def main():
    import os
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
    fs, bc = front_shell_g(), back_cover_g()
    for n, p in (("Frontschale", fs), ("Rueckdeckel", bc)):
        u2, l2 = C.split(p)
        cq.exporters.export(p, f"{out}/Cerebro_RevG_{n}.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(u2, f"{out}/g_{n}_oben.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(l2, f"{out}/g_{n}_unten.stl", tolerance=0.02, angularTolerance=0.15)
    t = target(CONT["PLUS"]).union(target(CONT["MINUS"]))
    m = None
    for x in MAGX:
        m = magnet_dev(x) if m is None else m.union(magnet_dev(x))
    dm = None
    for x in MAGX:
        dm = magnet_dock(x) if dm is None else dm.union(magnet_dock(x))
    parts = {"Zielkontakte": t, "Magnete_Geraet": m, "Diode": diode_g(), "Treiber": driver_g(), "Dock": dock_body(), "Dock_Deckel": dock_lid(),
             "Dock_Federkontakte": pogo(CONT["PLUS"]).union(pogo(CONT["MINUS"])), "Dock_Magnete": dm,
             "Dock_Platine": dock_board(), "Dock_USBC": usb_breakout(), "Dock_PTC": ptc()}
    for n, p in parts.items():
        cq.exporters.export(p, f"{out}/Cerebro_RevG_{n}.stl", tolerance=0.02, angularTolerance=0.15)
    # Druckorientierung Dock + Deckel (Boden flach)
    for n in ("Dock", "Dock_Deckel"):
        q = dev2tab(parts[n]).rotate((0, 0, 0), (1, 0, 0), 90)
        bb = q.val().BoundingBox()
        q = q.translate((-bb.xmin, -bb.ymin, -bb.zmin))
        cq.exporters.export(q, f"{out}/Cerebro_RevG_{n}_Druck.stl", tolerance=0.02, angularTolerance=0.15)
    wj = json.load(open(f"{out}/e_wiring.json"))
    wj["wires"] = wires_g() + dock_wires + CORD
    wj["bom"] += BOM_G
    json.dump(wj, open(f"{out}/g_wiring.json", "w"), ensure_ascii=False)
    asm = cq.Assembly(name="Cerebro_RevG")
    for n, p in parts.items():
        asm.add(p, name=n)
    asm.add(bc, name="Rueckdeckel")
    asm.add(fs, name="Frontschale")
    asm.export(f"{out}/Cerebro_RevG_Baugruppe_Dock.step")
    print("ok", round(F_BACK, 2), round(F_FRONT, 2))


if __name__ == "__main__":
    main()
