"""Cerebro Gehaeuse Rev C: kombiniertes Design aus den Bildrunden 1-5.
Basis Rev B (abgedichtet, J1 entfernt). Koordinaten wie Rev B: X = Xf, Y = Yf, Z = -D.
- Links: Hoch/Runter-Tasten (Schalter an ehemaligen J1-Pads), Stoessel mit O-Ring
- Rechts: REC als geriffelte Pille ueber eigenem Seitentaster (GPIO3), darunter Ein/Aus-Schieber
- Front: LED-Lichtleiter oben rechts, Zierraster (blind) oben, Fensterscheibe
- Ruecken: Vertiefung Antennenfeld (bei Metallgehaeuse Kunststoffeinsatz)
- Zweifarbig: Trennhoehe SPLIT_Y (Farbzone, Bauteil bleibt einteilig)
"""
import cadquery as cq
import gehaeuse_revB as B
from gehaeuse_revB import (rrect, box, cyl_x, cyl_y, cyl_z, ring, z, HOLES, DISPLAY_C, WIN, USB, SPK_C, SLIDER,
                           WALL, IN_X0, IN_X1, IN_Y0, IN_Y1, OUT_X0, OUT_X1, OUT_Y0, OUT_Y1, R_OUT, R_IN,
                           D_FRONT_OUT, D_FRONT_IN, D_PCB_F, D_PCB_B, D_BACK_IN, D_BACK_OUT, D_SPLIT, LAP,
                           GROOVE_IN, GROOVE_OUT, GROOVE_DEPTH, TONGUE_IN)

SPLIT_Y = 9.8                       # Farbtrennung unteres Band
NAV = {"UP": 26.0, "DOWN": 19.5}    # linke Wand, Yf
NAV_D = 6.5
NAV_BORE = 3.0
REC = dict(y=31.0, d=7.8, len=10.0, w=3.8)   # rechte Wand, Stadion-Durchbruch
LED = (27.5, 46.0)                  # Lichtleiter Front oben rechts
GRID = dict(cx=15.5, cy=46.2, cols=9, rows=3, pitch=1.5, dia=0.9, depth=0.5)
ANT = (1.5, 7.5, 40.5, 46.5)        # Antennenfeld Ruecken
SLIDER_ON_Y = 11.5


def slot_x(yc, dc, x0, x1, length, width):
    """Stadion (lang in Y) von x0 bis x1."""
    return cq.Workplane("YZ", origin=(x0, yc, z(dc))).slot2D(length, width, 0).extrude(x1 - x0)


def front_shell():
    s = rrect(OUT_X0, OUT_X1, OUT_Y0, OUT_Y1, D_FRONT_OUT, D_SPLIT, R_OUT)
    s = s.cut(rrect(IN_X0, IN_X1, IN_Y0, IN_Y1, D_FRONT_IN, D_SPLIT + 1, R_IN))
    s = s.cut(rrect(OUT_X0 + GROOVE_OUT, OUT_X1 - GROOVE_OUT, OUT_Y0 + GROOVE_OUT, OUT_Y1 - GROOVE_OUT,
                    D_SPLIT - LAP, D_SPLIT + 1, R_OUT - GROOVE_OUT))
    for (x, y) in HOLES:
        s = s.union(cyl_z(x, y, D_FRONT_IN - 0.01, D_PCB_F, 4.4))
        s = s.cut(cyl_z(x, y, D_PCB_F - 3.2, D_PCB_F + 0.01, 1.7))
    cx, cy = DISPLAY_C
    ch = 0.9
    s = s.cut(box(cx - WIN / 2, cx + WIN / 2, cy - WIN / 2, cy + WIN / 2, D_FRONT_OUT - 0.5, D_FRONT_IN + 0.5))
    s = s.cut(cq.Workplane("XY").workplane(offset=z(D_FRONT_OUT + ch)).center(cx, cy).rect(WIN, WIN)
              .workplane(offset=ch + 0.001).rect(WIN + 2 * ch, WIN + 2 * ch).loft())
    P = 30.4
    s = s.cut(box(cx - P / 2, cx + P / 2, cy - P / 2, cy + P / 2, D_FRONT_IN - 0.6, D_FRONT_IN + 0.5))
    u = USB
    s = s.cut(box(u["x"] - u["w"] / 2, u["x"] + u["w"] / 2, OUT_Y0 - 1, IN_Y0 + 0.5,
                  u["d"] - u["h"] / 2, u["d"] + u["h"] / 2).edges("|Y").fillet(1.6))
    s = s.cut(box(u["x"] - u["rw"] / 2, u["x"] + u["rw"] / 2, OUT_Y0 - 1, OUT_Y0 + 1.2,
                  u["d"] - u["rh"] / 2, u["d"] + u["rh"] / 2).edges("|Y").fillet(2.5))
    for d in (3.3, 5.7):
        s = s.cut(cyl_y(7.7, d, OUT_Y0 - 1, IN_Y0 + 0.5, 1.5))
        s = s.cut(cyl_y(7.7, d, IN_Y0 - 0.5, IN_Y0 + 0.01, 4.0))
    sx, sd = SPK_C
    for j, n in enumerate([8, 7, 8, 7, 8]):
        d = sd + (j - 2) * 1.5
        for i in range(n):
            s = s.cut(cyl_y(sx + (i - (n - 1) / 2) * 1.5, d, IN_Y1 - 0.5, OUT_Y1 + 1, 1.0))
    s = s.cut(box(sx - 6.5, sx + 6.5, IN_Y1 - 0.01, IN_Y1 + 0.6, sd - 3.7, sd + 3.7))
    s = s.cut(cyl_y(29.4, 5.9, IN_Y1 - 0.5, OUT_Y1 + 1, 1.8))
    s = s.cut(cyl_y(29.4, 5.9, IN_Y1 - 0.01, IN_Y1 + 0.5, 4.0))
    s = s.cut(cyl_x(42.7, 5.9, IN_X1 - 0.5, OUT_X1 + 1, 1.8))
    s = s.cut(cyl_x(42.7, 5.9, IN_X1 - 0.01, IN_X1 + 0.5, 4.0))
    sl = SLIDER
    s = s.cut(box(IN_X1 - 0.5, OUT_X1 + 1, sl["y"] - sl["len"] / 2, sl["y"] + sl["len"] / 2,
                  sl["d"] - sl["h"] / 2, sl["d"] + sl["h"] / 2))
    # Navigation links
    for y in NAV.values():
        s = s.cut(cyl_x(y, NAV_D, OUT_X0 - 1, IN_X0 + 0.5, NAV_BORE))
    # REC rechts
    s = s.cut(slot_x(REC["y"], REC["d"], IN_X1 - 0.5, OUT_X1 + 1, REC["len"] + 0.4, REC["w"]))
    # LED-Lichtleiter
    s = s.cut(cyl_z(LED[0], LED[1], D_FRONT_OUT - 0.5, D_FRONT_IN + 0.5, 1.8))
    # Zierraster blind
    g = GRID
    for r in range(g["rows"]):
        for c in range(g["cols"]):
            x = g["cx"] + (c - (g["cols"] - 1) / 2) * g["pitch"]
            y = g["cy"] + (r - (g["rows"] - 1) / 2) * g["pitch"]
            s = s.cut(cyl_z(x, y, D_FRONT_OUT - 0.1, D_FRONT_OUT + g["depth"], g["dia"]))
    return s


def back_cover():
    c = B.back_cover()
    x0, x1, y0, y1 = ANT
    c = c.cut(rrect(x0, x1, y0, y1, D_BACK_OUT - 0.4, D_BACK_OUT + 0.1, 0.8))
    return c


# ---------------- Bedienteile ----------------
def nav_cap(name, shape):
    y = NAV[name]
    if shape == "rund":
        head = cyl_x(y, NAV_D, OUT_X0 - 1.6, OUT_X0 - 0.3, 4.6)
    else:
        head = (cq.Workplane("YZ", origin=(OUT_X0 - 1.6, y, z(NAV_D))).rect(4.6, 4.6)
                .extrude(1.3).edges("|X").fillet(0.8))
    head = head.faces("<X").edges().fillet(0.3)
    stem = cyl_x(y, NAV_D, OUT_X0 - 0.31, -0.15, 2.6)
    cap = head.union(stem)
    sgn = 1 if name == "UP" else -1
    tri = (cq.Workplane("YZ", origin=(OUT_X0 - 1.7, y, z(NAV_D)))
           .polyline([(1.0 * sgn, 0), (-0.8 * sgn, 1.0), (-0.8 * sgn, -1.0)]).close().extrude(0.35))
    return cap.cut(tri)


def rec_cap():
    head = slot_x(REC["y"], REC["d"], OUT_X1 + 0.3, OUT_X1 + 1.6, REC["len"] + 1.0, REC["w"] + 0.6)
    head = head.faces(">X").edges().fillet(0.35)
    stem = slot_x(REC["y"], REC["d"], IN_X1 + 0.15, OUT_X1 + 0.31, REC["len"], REC["w"] - 0.4)
    cap = head.union(stem)
    for k in range(7):
        y = REC["y"] - 4.2 + k * 1.4
        cap = cap.cut(box(OUT_X1 + 1.3, OUT_X1 + 1.7, y - 0.25, y + 0.25, REC["d"] - 3, REC["d"] + 3))
    return cap


def slider_knob():
    sl = SLIDER
    k = box(IN_X1 - 0.4, OUT_X1 + 1.0, SLIDER_ON_Y - 1.3, SLIDER_ON_Y + 1.3, sl["d"] - 1.2, sl["d"] + 1.2)
    k = k.edges("|X").fillet(0.4)
    for dy in (-0.7, 0.0, 0.7):
        k = k.cut(box(OUT_X1 + 0.7, OUT_X1 + 1.1, SLIDER_ON_Y + dy - 0.15, SLIDER_ON_Y + dy + 0.15,
                      sl["d"] - 2, sl["d"] + 2))
    return k


def light_guide():
    return cyl_z(LED[0], LED[1], D_FRONT_OUT, 3.0, 1.7)


def screws():
    out = None
    for (x, y) in HOLES:
        h = cyl_z(x, y, D_BACK_OUT - 1.1, D_BACK_OUT - 0.05, 3.8).faces("<Z").edges().fillet(0.4)
        h = h.cut(cq.Workplane("XY").workplane(offset=z(D_BACK_OUT - 0.05) - 0.01).center(x, y)
                  .polygon(6, 1.5).extrude(0.8))
        out = h if out is None else out.union(h)
    return out


def reference():
    r = B.reference()
    for k in [k for k in r if k.startswith("Taster_")]:
        del r[k]
    for n, y in NAV.items():
        r["Taster_" + n] = box(1.2, 5.0, y - 2.0, y + 2.0, D_PCB_B, D_PCB_B + 4.0).union(cyl_x(y, NAV_D, 0.0, 1.2, 2.0))
    r["Taster_REC"] = box(32.0, 34.4, REC["y"] - 1.6, REC["y"] + 1.6, REC["d"] - 1.4, REC["d"] + 1.4).union(
        cyl_x(REC["y"], REC["d"], 34.4, 34.7, 1.6))
    return r


def split(shape):
    big = box(-20, 60, -20, SPLIT_Y, -20, 40)
    return shape.cut(big), shape.intersect(big)


if __name__ == "__main__":
    import os
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
    os.makedirs(out, exist_ok=True)
    fs, bc = front_shell(), back_cover()
    parts = {"Frontschale": fs, "Rueckdeckel": bc, "Taste_Hoch_rund": nav_cap("UP", "rund"),
             "Taste_Runter_rund": nav_cap("DOWN", "rund"), "Taste_Hoch_eckig": nav_cap("UP", "eckig"),
             "Taste_Runter_eckig": nav_cap("DOWN", "eckig"), "Taste_REC": rec_cap(), "Schieber": slider_knob(),
             "Lichtleiter": light_guide(), "Schrauben": screws()}
    for n, p in parts.items():
        cq.exporters.export(p, f"{out}/Cerebro_RevC_{n}.stl", tolerance=0.02, angularTolerance=0.15)
    for n, p in (("Frontschale", fs), ("Rueckdeckel", bc)):
        up, lo = split(p)
        cq.exporters.export(up, f"{out}/v_{n}_oben.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(lo, f"{out}/v_{n}_unten.stl", tolerance=0.02, angularTolerance=0.15)
    asm = cq.Assembly(name="Cerebro_RevC")
    for n, p in parts.items():
        if "eckig" in n:
            continue
        asm.add(p, name=n)
    for n, p in reference().items():
        asm.add(p, name="REF_" + n, color=cq.Color(0.1, 0.5, 0.2, 1))
    asm.export(f"{out}/Cerebro_RevC_Baugruppe.step")
    print("ok")
