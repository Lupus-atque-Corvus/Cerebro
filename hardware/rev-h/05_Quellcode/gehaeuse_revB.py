"""Cerebro Gehaeuse Rev B (3D-Druck-Passprobe, abgedichtet, J1 entfernt)
Basis: Waveshare ESP32-S3-ePaper-1.54G Datenpaket Rev 1.1
Modellkoordinaten: X = Xf (rechts), Y = Yf (oben), Z = -D (D = Tiefe ab Displayfront, +Z zeigt zum Betrachter).
Alle Masse in mm. Positionen mit [O] sind am Board nachzumessen.
"""
import cadquery as cq

# ---------------- Parameter ----------------
WALL = 2.4            # Wandstaerke (Dichtnut + Nut/Feder)
CLR = 0.3             # Spiel PCB <-> Wand
FRONT_WALL = 1.6      # Frontwand ueber Display (Fensterscheibe-Tasche 0,6 innen)
AIR = 0.2             # Luft Displayfront <-> Frontwand-Innenseite
BACK_WALL = 2.0

# Innenraum (Xf/Yf), PCB = 0..34 x 0..47.8, rechts Platz fuer Taster-Spitze 34.55, oben Lautsprecher-Bauraum bis 49.0
IN_X0, IN_X1 = -CLR, 34.9
IN_Y0, IN_Y1 = -CLR, 49.1
OUT_X0, OUT_X1 = IN_X0 - WALL, IN_X1 + WALL
OUT_Y0, OUT_Y1 = IN_Y0 - WALL, IN_Y1 + WALL
R_IN = 1.8            # PCB-Ecke R1,5 + 0,3 Spiel
R_OUT = R_IN + WALL

# Tiefen D
D_FRONT_OUT = -(AIR + FRONT_WALL)    # -1.4
D_FRONT_IN = -AIR                    # -0.2
D_PCB_F, D_PCB_B = 3.5, 4.5
D_BACK_IN = 13.6                     # J1 entfernt; Akku-Platzhalter bis 13,3
D_BACK_OUT = D_BACK_IN + BACK_WALL   # 15.6
D_SPLIT = 11.2
LAP = 1.2                            # Hoehe Zunge
LAP_CLR = 0.15
GROOVE_IN, GROOVE_OUT = 0.5, 1.5     # Dichtnut (Schnur Ø1,0) im Deckel, radial von aussen
GROOVE_DEPTH = 0.8
TONGUE_IN = 1.65                     # Zunge radial 1,65..Wand

HOLES = [(3.0, 1.7), (31.0, 1.7), (3.0, 45.7), (31.0, 45.7)]
DISPLAY_C = (17.0, 26.2)
WIN = 27.8
USB = dict(x=17.02, d=4.48, w=9.8, h=4.0, rw=12.5, rh=7.0)
SPK_C = (17.0, 4.75)
BUTTONS = {"T1": 17.0, "T2": 22.5, "REC": 28.0}   # linke Wand, Schalter an ehemaligen J1-Pads; Layout noch offen
BTN_D = 6.5
SLIDER = dict(y=9.5, d=6.15, len=8.0, h=3.0)


def z(d):
    return -d


def rrect(x0, x1, y0, y1, d0, d1, r):
    """Abgerundetes Rechteck-Prisma von Tiefe d0 bis d1."""
    w, h = x1 - x0, y1 - y0
    return (cq.Workplane("XY").workplane(offset=z(d1))
            .center((x0 + x1) / 2, (y0 + y1) / 2).rect(w, h).extrude(d1 - d0)
            .edges("|Z").fillet(r))


def box(x0, x1, y0, y1, d0, d1):
    return (cq.Workplane("XY").box(x1 - x0, y1 - y0, d1 - d0, centered=False)
            .translate((x0, y0, z(d1))))


def cyl_z(x, y, d0, d1, dia):
    return (cq.Workplane("XY").workplane(offset=z(d1)).center(x, y).circle(dia / 2).extrude(d1 - d0))


def cyl_y(x, d, y0, y1, dia):
    return (cq.Workplane("XZ", origin=(x, y1, z(d))).circle(dia / 2).extrude(y1 - y0))


def cyl_x(y, d, x0, x1, dia):
    return (cq.Workplane("YZ", origin=(x0, y, z(d))).circle(dia / 2).extrude(x1 - x0))


# ---------------- Frontschale ----------------
def ring(inset_a, inset_b, d0, d1):
    """Ring zwischen zwei Insets der Aussenkontur."""
    a = rrect(OUT_X0 + inset_a, OUT_X1 - inset_a, OUT_Y0 + inset_a, OUT_Y1 - inset_a, d0, d1, R_OUT - inset_a)
    b = rrect(OUT_X0 + inset_b, OUT_X1 - inset_b, OUT_Y0 + inset_b, OUT_Y1 - inset_b, d0 - 1, d1 + 1, R_OUT - inset_b)
    return a.cut(b)


def front_shell():
    s = rrect(OUT_X0, OUT_X1, OUT_Y0, OUT_Y1, D_FRONT_OUT, D_SPLIT, R_OUT)
    s = s.cut(rrect(IN_X0, IN_X1, IN_Y0, IN_Y1, D_FRONT_IN, D_SPLIT + 1, R_IN))
    # Aufnahme fuer Zunge: innen ab radial GROOVE_OUT wegnehmen
    s = s.cut(rrect(OUT_X0 + GROOVE_OUT, OUT_X1 - GROOVE_OUT, OUT_Y0 + GROOVE_OUT, OUT_Y1 - GROOVE_OUT,
                    D_SPLIT - LAP, D_SPLIT + 1, R_OUT - GROOVE_OUT))

    # Bosse fuer PCB-Schrauben (blind, Frontwand bleibt dicht)
    for (x, y) in HOLES:
        s = s.union(cyl_z(x, y, D_FRONT_IN - 0.01, D_PCB_F, 4.4))
        s = s.cut(cyl_z(x, y, D_PCB_F - 3.2, D_PCB_F + 0.01, 1.7))

    # Fenster: Durchbruch 27,8 mit Aussenfase, innen Tasche fuer Klarsichtscheibe 0,5 mm (30,4 x 30,4 x 0,6)
    cx, cy = DISPLAY_C
    ch = 0.9
    s = s.cut(box(cx - WIN / 2, cx + WIN / 2, cy - WIN / 2, cy + WIN / 2, D_FRONT_OUT - 0.5, D_FRONT_IN + 0.5))
    cham = (cq.Workplane("XY").workplane(offset=z(D_FRONT_OUT + ch)).center(cx, cy).rect(WIN, WIN)
            .workplane(offset=ch + 0.001).rect(WIN + 2 * ch, WIN + 2 * ch).loft())
    s = s.cut(cham)
    PANE = 30.4
    s = s.cut(box(cx - PANE / 2, cx + PANE / 2, cy - PANE / 2, cy + PANE / 2, D_FRONT_IN - 0.6, D_FRONT_IN + 0.5))

    # USB-C unten: Durchbruch + Senkung fuer Silikon-/TPU-Stopfen (1,2 tief)
    u = USB
    thru = box(u["x"] - u["w"] / 2, u["x"] + u["w"] / 2, OUT_Y0 - 1, IN_Y0 + 0.5, u["d"] - u["h"] / 2, u["d"] + u["h"] / 2)
    thru = thru.edges("|Y").fillet(1.6)
    rec = box(u["x"] - u["rw"] / 2, u["x"] + u["rw"] / 2, OUT_Y0 - 1, OUT_Y0 + 1.2, u["d"] - u["rh"] / 2, u["d"] + u["rh"] / 2)
    rec = rec.edges("|Y").fillet(2.5)
    s = s.cut(thru).cut(rec)

    # Mikrofon-/LED-Oeffnungen unten (U1/U2) [O] + Membrantasche Ø4,0 x 0,5 innen
    for d in (3.3, 5.7):
        s = s.cut(cyl_y(7.7, d, OUT_Y0 - 1, IN_Y0 + 0.5, 1.5))
        s = s.cut(cyl_y(7.7, d, IN_Y0 - 0.5, IN_Y0 + 0.01 + 0.0, 4.0))

    # Lautsprechergitter oben: 38 x Ø1,0 + Akustikvlies-Tasche 13 x 7,4 x 0,6 innen
    sx, sd = SPK_C
    for j, n in enumerate([8, 7, 8, 7, 8]):
        d = sd + (j - 2) * 1.5
        for i in range(n):
            s = s.cut(cyl_y(sx + (i - (n - 1) / 2) * 1.5, d, IN_Y1 - 0.5, OUT_Y1 + 1, 1.0))
    s = s.cut(box(sx - 6.5, sx + 6.5, IN_Y1 - 0.01, IN_Y1 + 0.6, sd - 3.7, sd + 3.7))

    # Belueftung SHTC3 [O] mit ePTFE-Membrantasche Ø4,0 x 0,5
    s = s.cut(cyl_y(29.4, 5.9, IN_Y1 - 0.5, OUT_Y1 + 1, 1.8))
    s = s.cut(cyl_y(29.4, 5.9, IN_Y1 - 0.01, IN_Y1 + 0.5, 4.0))
    s = s.cut(cyl_x(42.7, 5.9, IN_X1 - 0.5, OUT_X1 + 1, 1.8))
    s = s.cut(cyl_x(42.7, 5.9, IN_X1 - 0.01, IN_X1 + 0.5, 4.0))

    # Schieber-Schlitz rechts (haelt PWR-Taster), mit TPU-Manschette abzudichten
    sl = SLIDER
    s = s.cut(box(IN_X1 - 0.5, OUT_X1 + 1, sl["y"] - sl["len"] / 2, sl["y"] + sl["len"] / 2,
                  sl["d"] - sl["h"] / 2, sl["d"] + sl["h"] / 2))

    # Taster links: Bohrung Ø3,0 + aussen Tasche 0,8 tief fuer TPU-Tastermembran (7 x 17)
    for name, y in BUTTONS.items():
        s = s.cut(cyl_x(y, BTN_D, OUT_X0 - 1, IN_X0 + 0.5, 3.0))
    ys = list(BUTTONS.values())
    s = s.cut(box(OUT_X0 - 1, OUT_X0 + 0.8, min(ys) - 3.5, max(ys) + 3.5, BTN_D - 3.5, BTN_D + 3.5))
    return s


# ---------------- Rueckdeckel ----------------
def back_cover():
    c = rrect(OUT_X0, OUT_X1, OUT_Y0, OUT_Y1, D_SPLIT, D_BACK_OUT, R_OUT)
    # Zunge radial TONGUE_IN..Wand, in die Aufnahme der Frontschale
    t = rrect(OUT_X0 + TONGUE_IN, OUT_X1 - TONGUE_IN, OUT_Y0 + TONGUE_IN, OUT_Y1 - TONGUE_IN,
              D_SPLIT - LAP, D_SPLIT + 0.01, R_OUT - TONGUE_IN)
    c = c.union(t)
    c = c.cut(rrect(IN_X0, IN_X1, IN_Y0, IN_Y1, D_SPLIT - LAP - 1, D_BACK_IN, R_IN))
    # Dichtnut fuer Rundschnur Ø1,0 (0,8 tief) in der Stirnflaeche
    c = c.cut(ring(GROOVE_IN, GROOVE_OUT, D_SPLIT - 0.01, D_SPLIT + GROOVE_DEPTH))
    # Schraubdome, Senkung Ø5,0 x 1,2 fuer Schraube + O-Ring-Scheibe
    for (x, y) in HOLES:
        c = c.union(cyl_z(x, y, D_PCB_B + 0.2, D_BACK_IN + 0.01, 3.8))
        c = c.cut(cyl_z(x, y, D_PCB_B, D_BACK_OUT + 0.1, 2.4))
        c = c.cut(cyl_z(x, y, D_BACK_OUT - 1.2, D_BACK_OUT + 0.1, 5.0))
    return c


# ---------------- Referenzbaugruppe (nur zur Pruefung) ----------------
def reference():
    parts = {}
    pcb = rrect(0, 34.0, 0, 47.8, D_PCB_F, D_PCB_B, 1.5)
    for (x, y) in HOLES:
        pcb = pcb.cut(cyl_z(x, y, D_PCB_F - 0.1, D_PCB_B + 0.1, 2.1))
    parts["PCB"] = pcb
    parts["Display_Panel"] = box(1.1, 32.9, 4.78, 42.1, 0.0, 1.0)
    parts["Display_Unterbau"] = box(1.1, 32.9, 6.28, 42.1, 1.0, 3.5)
    parts["Fensterscheibe"] = box(17.0 - 15.1, 17.0 + 15.1, 26.2 - 15.1, 26.2 + 15.1, D_FRONT_IN - 0.5, D_FRONT_IN)
    parts["USB_C"] = box(11.25, 22.79, 0.0, 7.2, 2.88, 6.12)
    parts["ESP32"] = box(9.39, 16.57, 25.85, 33.03, 4.5, 5.38)
    parts["TF_Halter"] = box(18.82, 33.82, 24.61, 40.71, 3.9, 6.35)
    parts["MX_unten"] = box(0.0, 4.0, 4.7, 12.3, 4.5, 10.0)
    parts["MX_oben"] = box(0.0, 4.0, 31.6, 39.2, 4.5, 10.0)
    parts["Antenne"] = box(1.17, 7.32, 40.6, 42.58, 4.5, 5.5)
    parts["Spule"] = box(12.55, 16.55, 34.9, 39.3, 4.53, 7.3)
    parts["Mic"] = box(6.4, 9.0, 0.3, 3.7, 4.5, 5.5)
    parts["BOOT"] = box(30.55, 34.55, 17.7, 22.3, 4.0, 7.8)
    parts["PWR"] = box(30.55, 34.55, 7.2, 11.8, 4.0, 7.8)
    # Taster-Platzhalter an den ehemaligen J1-Pads: Koerper 3,8 x 4,0 x 4,0 + Stoessel Ø2,0
    for n, y in BUTTONS.items():
        parts["Taster_" + n] = box(1.2, 5.0, y - 2.0, y + 2.0, D_PCB_B, D_PCB_B + 4.0).union(
            cyl_x(y, BTN_D, 0.0, 1.2, 2.0))
    parts["Lautsprecher_Bauraum"] = box(9.5, 24.5, 42.4, 49.0, 0.5, 9.0)
    parts["Akku_Platzhalter"] = box(9.7, 31.7, 7.5, 41.5, 7.3, 13.3)
    return parts


if __name__ == "__main__":
    import os
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
    os.makedirs(out, exist_ok=True)
    fs, bc, ref = front_shell(), back_cover(), reference()
    cq.exporters.export(fs, f"{out}/Cerebro_RevB_Frontschale.stl", tolerance=0.01, angularTolerance=0.1)
    cq.exporters.export(bc, f"{out}/Cerebro_RevB_Rueckdeckel.stl", tolerance=0.01, angularTolerance=0.1)
    asm = cq.Assembly(name="Cerebro_RevB")
    asm.add(fs, name="Frontschale", color=cq.Color(0.8, 0.8, 0.82, 1))
    asm.add(bc, name="Rueckdeckel", color=cq.Color(0.6, 0.62, 0.66, 1))
    for n, p in ref.items():
        asm.add(p, name="REF_" + n, color=cq.Color(0.1, 0.5, 0.2, 1))
    asm.save(f"{out}/Cerebro_RevB_Baugruppe.step")
    cq.exporters.export(fs, f"{out}/Cerebro_RevB_Frontschale.step")
    cq.exporters.export(bc, f"{out}/Cerebro_RevB_Rueckdeckel.step")
    print("ok")
