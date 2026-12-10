"""Cerebro Rev F: Rev E + Ladekontakte (Pogo) im Rueckdeckel + Ladeschale (Dock).
Geraet liegt mit dem Ruecken in der Schale, Display oben. Koordinaten: X = Xf, Y = Yf, Z = -D.
Geraet: 2 Mill-Max-Zielkontakte (flach) + 2 Magnete Ø6x2 im Ruecken, Yf 3,6.
Dock: 2 Mill-Max 0906 Federkontakte + 2 Magnete, Versorgung ueber USB-C-Kabel.
"""
import json
import cadquery as cq
import gehaeuse_revC as C
import gehaeuse_revE as E
import gehaeuse_revD as Dd
from gehaeuse_revC import rrect, box, cyl_z, z, OUT_X0, OUT_X1, OUT_Y0, OUT_Y1, R_OUT, D_BACK_IN, D_BACK_OUT, IN_X0, IN_X1, IN_Y0, IN_Y1

CY = 3.6                                  # Lage der Kontaktreihe (Yf)
CONT = {"PLUS": 17.0 - 3.81, "MINUS": 17.0 + 3.81}   # Abstand 7,62 = 3 x 2,54 (Lochraster im Dock)
MAG = {"N": 8.5, "S": 25.5}               # gegenpolig -> Andocken nur in einer Richtung
MAG_D, MAG_H = 6.0, 2.0
LY_PT = (0.6, 0.6, 13.0)                  # Kordelkanal: Kreuzungspunkt Xf / Yf / D
LY_DIA = 1.8                              # fuer Kordel Ø1,0-1,5
LY_BLOCK_D0 = 11.6
MAG_Y = 3.2                               # Magnetreihe (Abstand zu den Akku-Eckwinkeln)
TGT = dict(hole=1.42, head=2.6, head_h=0.4, shank=2.6)   # Zielkontakt [O] Masse aus Mill-Max-Zeichnung pruefen
DIODE = (15.4, 18.4, 4.7, 6.3, 7.0, 8.1)  # B5819W SOD-123
VBUS_TAP = (21.6, 7.5, 4.65)              # [O] VBUS-Loetpunkt hinter der USB-C-Buchse am Board suchen
GND_TAP = (19.5, 3.8, 6.2)                # Blechgehaeuse USB-C (Schirm = GND, mit Durchgangspruefer pruefen)


def back_cover():
    c = E.back_cover()
    for x in CONT.values():
        c = c.cut(cyl_z(x, CY, D_BACK_IN - 1, D_BACK_OUT + 1, TGT["hole"]))
        c = c.cut(cyl_z(x, CY, D_BACK_OUT - TGT["head_h"], D_BACK_OUT + 1, TGT["head"] + 0.1))
        # Dichtkragen innen (Epoxid-Ring)
        c = c.union(cyl_z(x, CY, D_BACK_IN - 1.0, D_BACK_IN + 0.01, 3.0).cut(
            cyl_z(x, CY, D_BACK_IN - 2, D_BACK_IN + 1, TGT["hole"])))
    for x in MAG.values():
        c = c.cut(cyl_z(x, MAG_Y, D_BACK_IN - 0.01, D_BACK_IN + 1.5, MAG_D + 0.15))
    # Kordel-Oese unten links: Eckblock (verschmilzt mit Schraubdom M1) + Winkelkanal Ø1,8
    blk = box(IN_X0 - 0.01, 2.6, IN_Y0 - 0.01, 2.6, LY_BLOCK_D0, D_BACK_IN + 0.01)
    c = c.union(blk)
    cx, cy, cd = LY_PT
    ch_a = cq.Workplane("XZ", origin=(cx, cy + 1.0, z(cd))).circle(LY_DIA / 2).extrude(cy + 1.0 - (OUT_Y0 - 1.0))
    ch_b = cq.Workplane("YZ", origin=(OUT_X0 - 1.0, cy, z(cd))).circle(LY_DIA / 2).extrude(cx + 1.0 - (OUT_X0 - 1.0))
    c = c.cut(ch_a).cut(ch_b)
    # Einfuehrfasen aussen
    c = c.cut(cq.Workplane("XZ", origin=(cx, OUT_Y0 + 0.6, z(cd))).circle(LY_DIA / 2).workplane(offset=0.8)
              .circle(LY_DIA / 2 + 0.6).loft())
    c = c.cut(cq.Workplane("YZ", origin=(OUT_X0 + 0.6, cy, z(cd))).circle(LY_DIA / 2).workplane(offset=-0.8)
              .circle(LY_DIA / 2 + 0.6).loft())
    # Markierung: kleine Rille zwischen den Kontakten (Lage-Hinweis)
    c = c.cut(box(15.0, 19.0, CY - 0.3, CY + 0.3, D_BACK_OUT - 0.25, D_BACK_OUT + 0.1))
    return c


def target(x):
    head = cyl_z(x, CY, D_BACK_OUT - TGT["head_h"], D_BACK_OUT, TGT["head"])
    shank = cyl_z(x, CY, D_BACK_OUT - TGT["head_h"] - TGT["shank"], D_BACK_OUT - TGT["head_h"] + 0.01, TGT["hole"])
    return head.union(shank)


def magnet_dev(x):
    return cyl_z(x, MAG_Y, D_BACK_IN + 1.5 - MAG_H, D_BACK_IN + 1.5, MAG_D)


def diode():
    x0, x1, y0, y1, d0, d1 = DIODE
    return box(x0, x1, y0, y1, d0, d1)


# ---------------- Ladeschale ----------------
CLR = 0.4
D0 = D_BACK_OUT                 # Auflage = Geraeteruecken
FLOOR = 2.5
POCKET_H = 4.5                  # unter den Seitentasten (bis D 10,4) bleiben
CAV = 8.0                       # Hohlraum unter dem Boden
LID = 1.6
DK = dict(x0=OUT_X0 - CLR - 5.0, x1=OUT_X1 + CLR + 5.0, y0=OUT_Y0 - CLR - 5.0, y1=OUT_Y1 + CLR + 5.0, r=R_OUT + CLR + 5.0)
POGO = dict(len=6.25, body=1.5, plunger=1.067, init=5.0, mid=0.71, tail=1.75)
BOARD_D0 = D0 + POGO["init"] - POGO["mid"]          # Oberseite Lochrasterplatine
BOARD_T = 1.6


def dock_body():
    x0, x1, y0, y1, r = DK["x0"], DK["x1"], DK["y0"], DK["y1"], DK["r"]
    d_top, d_bot = D0 - POCKET_H, D0 + FLOOR + CAV
    b = rrect(x0, x1, y0, y1, d_top, d_bot, r)
    b = b.faces("<Z").edges().fillet(1.2)
    # Mulde fuer das Geraet
    b = b.cut(rrect(OUT_X0 - CLR, OUT_X1 + CLR, OUT_Y0 - CLR, OUT_Y1 + CLR, d_top - 1, D0, R_OUT + CLR))
    b = b.cut(cq.Workplane("XY").workplane(offset=z(D0) - 0.01).center(17.0, OUT_Y1 + CLR)
              .ellipse(9.0, 7.0).extrude(POCKET_H + 1))       # Griffmulde oben
    # Aussparung unten links fuer die Kordel
    b = b.cut(rrect(x0 - 1, OUT_X0 + 3.5, y0 - 1, OUT_Y0 + 3.5, d_top - 1, D0, 2.0))
    # Hohlraum unten
    b = b.cut(rrect(x0 + 2.0, x1 - 2.0, y0 + 2.0, y1 - 2.0, D0 + FLOOR, d_bot + 1, r - 2.0))
    # Pogo-Bohrungen + Magnettaschen (von unten, 0,5 Haut)
    for x in CONT.values():
        b = b.cut(cyl_z(x, CY, D0 - 1, D0 + FLOOR + 1, POGO["body"] + 0.1))
    for x in MAG.values():
        b = b.cut(cyl_z(x, MAG_Y, D0 + 0.5, D0 + FLOOR + 0.1, MAG_D + 0.15))
    # Platinenstuetzen
    for (x, y) in ((11.0, 0.2), (23.0, 0.2), (11.0, 7.0), (23.0, 7.0)):
        b = b.union(cyl_z(x, y, D0 + FLOOR - 0.01, BOARD_D0, 2.6))
    # USB-C-Ausschnitt hinten (Kabel)
    b = b.cut(box(17.0 - 4.9, 17.0 + 4.9, y1 - 3, y1 + 1, D0 + FLOOR + 3.0 - 1.9, D0 + FLOOR + 3.0 + 1.9)
              .edges("|Y").fillet(1.0))
    return b


def dock_lid():
    x0, x1, y0, y1, r = DK["x0"], DK["x1"], DK["y0"], DK["y1"], DK["r"]
    d = D0 + FLOOR + CAV
    lid = rrect(x0 + 2.15, x1 - 2.15, y0 + 2.15, y1 - 2.15, d - LID, d, r - 2.15)
    return lid


def pogo(x):
    tip_d = D0                                       # Mitte Hub: Spitze an Geraeteruecken
    body = cyl_z(x, CY, BOARD_D0 - 3.2, BOARD_D0, POGO["body"])
    plunger = cyl_z(x, CY, tip_d, BOARD_D0 - 3.19, POGO["plunger"]).faces(">Z").edges().fillet(0.3)
    tail = cyl_z(x, CY, BOARD_D0, BOARD_D0 + BOARD_T + 0.3, 0.45)
    return body.union(plunger).union(tail)


def magnet_dock(x):
    return cyl_z(x, MAG_Y, D0 + 0.5, D0 + 0.5 + MAG_H, MAG_D)


def dock_board():
    b = box(9.4, 24.6, -1.4, 8.6, BOARD_D0, BOARD_D0 + BOARD_T)
    for x in CONT.values():
        b = b.cut(cyl_z(x, CY, BOARD_D0 - 1, BOARD_D0 + BOARD_T + 1, 1.0))
    return b


def usb_breakout():
    y1 = DK["y1"] - 2.0
    d = D0 + FLOOR + 3.0
    pcb = box(17.0 - 6.5, 17.0 + 6.5, y1 - 11.0, y1 - 0.2, d + 1.9, d + 3.3)
    jack = box(17.0 - 4.47, 17.0 + 4.47, y1 - 7.3, y1 + 0.3, d - 1.58, d + 1.58)
    return pcb.union(jack)


def ptc():
    return box(15.5, 18.5, 12.0, 13.6, BOARD_D0, BOARD_D0 + 1.0)


T0 = (CONT["PLUS"], CY, D_BACK_OUT - TGT["head_h"] - TGT["shank"])
T1 = (CONT["MINUS"], CY, D_BACK_OUT - TGT["head_h"] - TGT["shank"])
WIRES_DEV = [
    {"name": "Ladekontakt + → Schottky B5819W (Anode)", "col": "#e3312b",
     "pts": [[T0[0], T0[1], T0[2] - 0.2, "k"], [T0[0], 4.2, 11.6, "k"], [14.8, 5.4, 9.6, "p"], [DIODE[0] + 0.2, 5.5, 7.6, "p"]]},
    {"name": "Schottky (Kathode) → VBUS hinter USB-C [Lötpunkt prüfen]", "col": "#e3312b",
     "pts": [[DIODE[1] - 0.2, 5.5, 7.6, "p"], [20.4, 6.6, 7.0, "p"], [VBUS_TAP[0], VBUS_TAP[1], VBUS_TAP[2] + 0.2, "p"]]},
    {"name": "Ladekontakt − → GND (USB-C-Blechgehäuse)", "col": "#151515",
     "pts": [[T1[0], T1[1], T1[2] - 0.2, "k"], [T1[0], 2.8, 11.4, "k"], [20.2, 2.6, 8.4, "p"], [GND_TAP[0], GND_TAP[1], GND_TAP[2] + 0.1, "p"]]},
]
CORD = [{"name": "Kordel Ø1,2 (Trageband, Sicherheitsverschluss am Hals)", "col": "#2a2c30",
         "pts": [[OUT_X0 - 0.3, LY_PT[1], LY_PT[2], "k"], [OUT_X0 - 4.0, LY_PT[1] - 0.5, LY_PT[2], "k"], [OUT_X0 - 7.0, OUT_Y0 - 3.0, LY_PT[2], "k"],
                 [OUT_X0 - 5.5, OUT_Y0 - 9.0, LY_PT[2], "k"], [LY_PT[0] - 0.5, OUT_Y0 - 4.0, LY_PT[2], "k"], [LY_PT[0], OUT_Y0 - 0.3, LY_PT[2], "k"]]}]
DOCK_Y1 = DK["y1"] - 2.0
DB = D0 + FLOOR + 3.0
WIRES_DOCK = [
    {"name": "Dock: USB-C VBUS → PTC → Federkontakt +", "col": "#e3312b",
     "pts": [[15.0, DOCK_Y1 - 10.6, DB + 1.6, "d"], [15.0, 30.0, BOARD_D0 + 2.6, "d"], [16.0, 13.6, BOARD_D0 + 1.6, "d"], [16.6, 12.8, BOARD_D0 + 1.1, "d"]]},
    {"name": "Dock: PTC → Federkontakt +", "col": "#e3312b",
     "pts": [[17.4, 12.0, BOARD_D0 + 1.1, "d"], [16.0, 9.5, BOARD_D0 + 1.9, "d"], [CONT["PLUS"], CY, BOARD_D0 + BOARD_T + 0.35, "d"]]},
    {"name": "Dock: USB-C GND → Federkontakt −", "col": "#151515",
     "pts": [[19.0, DOCK_Y1 - 10.6, DB + 1.6, "d"], [19.0, 30.0, BOARD_D0 + 2.8, "d"], [19.6, 9.0, BOARD_D0 + 2.0, "d"], [CONT["MINUS"], CY, BOARD_D0 + BOARD_T + 0.35, "d"]]},
]

BOM_F = [
    ["Zielkontakt Gerät (2x)", "Mill-Max 3024-0-00-15-00-00-03-0", "flach, Lötkelch bis AWG22, Einpressen in Bohrung 1,422 mm, Gold", "Mill-Max / DigiKey / Mouser"],
    ["Alternative Zielkontakt", "Mill-Max 1954-0-00-15-00-00-03-0", "flach, Einpressen in 1,422 mm", "Mill-Max / DigiKey"],
    ["Federkontakt Dock (2x, besser 4x)", "Mill-Max 0906-2-15-20-75-14-11-0", "Ø1,5, Länge 6,25, Hub 1,4, 60 g bei Mitte Hub, Gold", "DigiKey"],
    ["Magnete (4x)", "NdFeB-Scheibe Ø6 × 2 mm, N45, vernickelt", "2 im Gerät, 2 im Dock, gegenpolig", "z. B. supermagnete.de"],
    ["Schottky-Diode", "B5819W (SOD-123, 1 A, 40 V)", "Ladekontakt + → VBUS; verhindert 5 V an den offenen Kontakten", ""],
    ["Dock: USB-C-Buchse", "USB-C-Breakout mit 5,1-kΩ-Widerständen an CC1/CC2", "sonst liefern C-auf-C-Netzteile keine 5 V", ""],
    ["Dock: Sicherung", "PTC 0,5 A Haltestrom (1206)", "schützt bei Kurzschluss der Federkontakte", ""],
    ["Dock: Lochraster", "Stück 15 × 10 mm, Raster 2,54", "Federkontakte im Abstand 7,62 (3 Raster)", ""],
]


def ref_check_parts():
    return {"tgtP": target(CONT["PLUS"]), "tgtM": target(CONT["MINUS"]), "magN": magnet_dev(MAG["N"]),
            "magS": magnet_dev(MAG["S"]), "diode": diode()}


# ================= Rev F: Halterungen am Gehaeuse fuer alle Kabel und Bauteile =================
DRIVER_F = (23.0, 28.0, 1.0, 5.0, 7.1, 9.1)      # Treiberpaket liegt in der Elektronikschale
DIODE_F = (15.4, 18.4, 4.7, 6.3, 7.1, 8.2)
TRAY_FLOOR = (6.5, 7.1)
RIGHT_COMBS = (12.0, 19.5)                       # Kabelkaemme rechte Wand (Yf)
RC_SLOTS = (32.6, 33.4)                          # Xf der beiden Leitungen (GND, GPIO3)
RC_D = 9.9
ARM_Y = (13.5, 14.5)                             # Kabelarm links
ARM_SLOTS = (5.2, 6.0, 6.8, 7.6)
ARM_D = 9.4
TOP_COMB = (26.6, 29.0, 48.1, 49.1, 4.8, 6.8)    # oben, fuer LED-Paar (Xf 27,4 / 28,2)


def driver_f():
    x0, x1, y0, y1, d0, d1 = DRIVER_F
    return box(x0, x1, y0, y1, d0, d1).edges("|Z").fillet(0.8)


def diode_f():
    x0, x1, y0, y1, d0, d1 = DIODE_F
    return box(x0, x1, y0, y1, d0, d1)


def holders():
    """Alle Halter, die an die Frontschale angeformt werden."""
    h = []
    # 1) Elektronikschale unten (Boden ueber USB-C, Taschen fuer Treiber und Diode)
    f0, f1 = TRAY_FLOOR
    tray = box(14.8, 28.6, IN_Y0, 6.0, f0, f1)
    tray = tray.union(box(22.4, 23.0, 0.4, 5.6, f1 - 0.01, 8.0)).union(box(28.0, 28.6, 0.4, 5.6, f1 - 0.01, 8.0))
    tray = tray.union(box(22.4, 28.6, 5.0, 5.6, f1 - 0.01, 8.0))
    tray = tray.union(box(14.8, 15.4, 4.1, 6.0, f1 - 0.01, 7.8)).union(box(18.4, 19.0, 4.1, 6.0, f1 - 0.01, 7.8))
    tray = tray.union(box(14.8, 19.0, 4.1, 4.7, f1 - 0.01, 7.8))
    h.append(tray)
    # 2) Kabelkaemme rechte Wand: Schlitze von hinten offen (Leitungen einlegen, Deckel schliesst)
    for y in RIGHT_COMBS:
        cmb = box(31.9, IN_X1 + 0.01, y - 1.0, y + 1.0, 8.8, 10.0)
        for x in RC_SLOTS:
            cmb = cmb.cut(box(x - 0.3, x + 0.3, y - 2, y + 2, RC_D - 0.35, 11))
        h.append(cmb)
    # 3) Kabelarm links unter J1 (zwischen MX-Stecker und Taster RUNTER)
    arm = box(IN_X0 - 0.01, 8.4, ARM_Y[0], ARM_Y[1], 8.4, 10.0)
    for x in ARM_SLOTS:
        arm = arm.cut(box(x - 0.3, x + 0.3, ARM_Y[0] - 1, ARM_Y[1] + 1, ARM_D - 0.35, 11))
    h.append(arm)
    # 4) Kabelkamm oben fuer LED-Paar (Leitungen laufen hier in Tiefenrichtung)
    x0, x1, y0, y1, d0, d1 = TOP_COMB
    tc = box(x0, x1, y0, IN_Y1 + 0.01, d0, d1)
    for x in (27.4, 28.2):
        tc = tc.cut(box(x - 0.3, x + 0.3, y0 - 1, 48.9, d0 - 1, d1 + 1))
    h.append(tc)
    # 5) Huelse fuer Lichtleiter + LED-Auflage
    x, y = C.LED
    h.append(cyl_z(x, y, C.D_FRONT_IN - 0.01, E.LG_END, 3.4).cut(cyl_z(x, y, C.D_FRONT_IN - 1, E.LG_END + 1, 1.8)))
    return h


def front_shell_f():
    s = E.front_shell()
    for h in holders():
        s = s.union(h)
    return s


def wires_f():
    """Kabelwege Rev F: durch die Halter gefuehrt."""
    import copy
    W = copy.deepcopy(E.WIRES)
    P = E.P
    dc = ((DRIVER_F[0] + DRIVER_F[1]) / 2, (DRIVER_F[2] + DRIVER_F[3]) / 2)
    byname = {w["name"]: w for w in W}
    byname["GPIO3 → Taster REC"]["pts"] = [P("GPIO3"), [2.83, 23.64, 5.3, "p"], [6.4, 22.6, 7.6, "p"], [6.0, 16.0, 9.2, "p"],
        [6.0, 14.0, ARM_D, "p"], [6.4, 9.0, 10.4, "p"], [7.2, 6.6, 10.6, "p"], [20.0, 6.6, 10.6, "p"], [31.0, 6.8, 10.2, "p"],
        [33.4, 9.0, RC_D, "p"], [33.4, 12.0, RC_D, "p"], [33.4, 19.5, RC_D, "p"], [33.4, 23.0, RC_D, "p"], [33.2, 25.4, 9.4, "p"]]
    byname["GND → Treiber → Taster REC"]["pts"] = [P("GND"), [5.37, 23.64, 5.6, "p"], [7.0, 22.4, 8.0, "p"], [6.8, 16.0, 9.2, "p"],
        [6.8, 14.0, ARM_D, "p"], [7.4, 9.0, 10.6, "p"], [8.0, 5.8, 11.0, "p"], [dc[0] - 2.0, 4.6, 9.6, "p"], [dc[0] + 2.5, 5.9, 10.0, "p"],
        [31.0, 6.0, 10.0, "p"], [32.6, 9.0, RC_D, "p"], [32.6, 12.0, RC_D, "p"], [32.6, 19.5, RC_D, "p"], [32.6, 23.0, RC_D, "p"], [33.2, 26.6, 9.4, "p"]]
    byname["GPIO44 → Gate (Treiber)"]["pts"] = [P("GPIO44"), [5.37, 16.02, 5.4, "p"], [7.6, 15.6, 8.6, "p"], [7.6, 14.0, ARM_D, "p"],
        [7.8, 9.0, 9.8, "p"], [8.6, 6.4, 9.8, "p"], [dc[0] - 2.6, 3.4, 9.4, "p"], [dc[0] - 2.2, 3.0, 8.6, "p"]]
    mx, my = Dd.MOTOR["x"], Dd.MOTOR["y"]
    byname["Treiber Drain → Motor −"]["pts"] = [[dc[0] - 1.5, 2.0, 8.6, "p"], [dc[0] - 3.5, 1.4, 9.6, "p"], [12.0, 5.0, 11.2, "p"],
        [9.0, 6.2, 11.6, "p"], [8.6, 9.0, 11.8, "p"], [8.6, 16.0, 12.0, "c"], [mx + 3.04, my - 3.04, 12.3, "c"]]
    pts = byname["3V3 → Motor +"]["pts"]
    pts[-1] = [mx + 3.45, my + 2.39, 12.3, "c"]
    byname["GPIO1 → Taster HOCH"]["pts"] = [P("GPIO1"), [2.83, 28.72, 5.3, "p"], [2.83, 26.6, 5.3, "p"], [3.9, 26.6, 7.0, "p"], [3.0, 28.0, 7.4, "p"]]
    for nm, xx in (("3V3 → R 100 Ω → LED (Anode)", 27.4), ("GPIO43 → LED (Kathode, aktiv LOW)", 28.2)):
        pts = byname[nm]["pts"]
        # Abschnitt am oberen Kamm: senkrecht durch den Kamm (Yf 48,6)
        k = [i for i, p in enumerate(pts) if abs(p[1] - 48.6) < 0.01]
        pts[k[0]][2] = 7.6
        pts.insert(k[0] + 1, [xx, 48.6, 5.8, "p"])
    dev = copy.deepcopy(WIRES_DEV)
    dev[0]["pts"] = [[T0[0], T0[1], T0[2] - 0.2, "k"], [T0[0], 4.2, 11.6, "k"], [14.6, 5.4, 9.8, "p"], [15.6, 5.5, 7.7, "p"]]
    dev[1]["pts"] = [[18.2, 5.5, 7.7, "p"], [20.0, 6.6, 7.4, "p"], [21.6, 7.9, 6.6, "p"], [VBUS_TAP[0], 7.6, VBUS_TAP[2] + 0.2, "p"]]
    dev[2]["pts"] = [[T1[0], T1[1], T1[2] - 0.2, "k"], [T1[0], 2.8, 11.6, "k"], [20.6, 2.2, 9.2, "p"], [20.4, 1.0, 7.4, "p"],
                     [GND_TAP[0], 1.2, GND_TAP[2] + 0.1, "p"]]
    return W + dev


if __name__ == "__main__":
    import os
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
    bc = back_cover()
    fs = front_shell_f()
    for n, p in (("Frontschale", fs),):
        u2, l2 = C.split(p)
        cq.exporters.export(p, f"{out}/Cerebro_RevF_{n}.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(u2, f"{out}/f_{n}_oben.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(l2, f"{out}/f_{n}_unten.stl", tolerance=0.02, angularTolerance=0.15)
    up, lo = C.split(bc)
    cq.exporters.export(bc, f"{out}/Cerebro_RevF_Rueckdeckel.stl", tolerance=0.02, angularTolerance=0.15)
    cq.exporters.export(up, f"{out}/f_Rueckdeckel_oben.stl", tolerance=0.02, angularTolerance=0.15)
    cq.exporters.export(lo, f"{out}/f_Rueckdeckel_unten.stl", tolerance=0.02, angularTolerance=0.15)
    t = target(CONT["PLUS"]).union(target(CONT["MINUS"]))
    m = magnet_dev(MAG["N"]).union(magnet_dev(MAG["S"]))
    parts = {"Zielkontakte": t, "Magnete_Geraet": m, "Diode": diode_f(), "Treiber": driver_f(), "Dock": dock_body(), "Dock_Deckel": dock_lid(),
             "Dock_Federkontakte": pogo(CONT["PLUS"]).union(pogo(CONT["MINUS"])),
             "Dock_Magnete": magnet_dock(MAG["N"]).union(magnet_dock(MAG["S"])), "Dock_Platine": dock_board(),
             "Dock_USBC": usb_breakout(), "Dock_PTC": ptc()}
    for n, p in parts.items():
        cq.exporters.export(p, f"{out}/Cerebro_RevF_{n}.stl", tolerance=0.02, angularTolerance=0.15)
    wj = json.load(open(f"{out}/e_wiring.json"))
    wj["wires"] = wires_f() + WIRES_DOCK + CORD
    wj["bom"] += BOM_F
    json.dump(wj, open(f"{out}/f_wiring.json", "w"), ensure_ascii=False)
    asm = cq.Assembly(name="Cerebro_RevF")
    for n, p in parts.items():
        asm.add(p, name=n)
    asm.add(bc, name="Rueckdeckel")
    asm.add(fs, name="Frontschale")
    asm.export(f"{out}/Cerebro_RevF_Baugruppe_Dock.step")
    print("ok")


