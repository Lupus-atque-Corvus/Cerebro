"""Cerebro Gehaeuse Rev D: Basis Rev C, Variante V6, fingergerechte Tasten, Vibrationsmotor.
Koordinaten wie Rev B/C: X = Xf, Y = Yf, Z = -D.
"""
import cadquery as cq
import gehaeuse_revC as C
from gehaeuse_revC import (rrect, box, cyl_x, cyl_z, z, slot_x, OUT_X0, OUT_X1, IN_X1, D_BACK_IN, SLIDER)

# Navigation links: Koepfe 9,0 x 7,0, Abstand 10,5
C.NAV = {"UP": 27.5, "DOWN": 17.0}
NAV_HEAD = dict(h=9.0, w=7.0, d=6.0, r=2.0, proud=1.6)
REC_HEAD = dict(len=14.0, w=7.0, d=6.5, proud=1.6)
SLI_HEAD = dict(h=5.0, w=5.5, proud=1.4)
MOTOR = dict(x=4.8, y=22.2, dia=8.0, h=2.7)   # ERM-Muenzmotor, am Rueckdeckel innen geklebt


def front_shell():
    return C.front_shell()


def back_cover():
    c = C.back_cover()
    m = MOTOR
    ring = cyl_z(m["x"], m["y"], D_BACK_IN - 0.8, D_BACK_IN + 0.01, m["dia"] + 1.6).cut(
        cyl_z(m["x"], m["y"], D_BACK_IN - 1.0, D_BACK_IN + 0.1, m["dia"] + 0.4))
    return c.union(ring)


def nav_cap(name):
    y = C.NAV[name]
    h = NAV_HEAD
    head = (cq.Workplane("YZ", origin=(OUT_X0 - 0.3 - h["proud"], y, z(h["d"]))).rect(h["h"], h["w"])
            .extrude(h["proud"]).edges("|X").fillet(h["r"]))
    head = head.faces("<X").edges().fillet(0.5)
    stem = cyl_x(y, C.NAV_D, OUT_X0 - 0.31, -0.15, 2.6)
    cap = head.union(stem)
    s = 1 if name == "UP" else -1
    tri = (cq.Workplane("YZ", origin=(OUT_X0 - 0.3 - h["proud"] - 0.1, y, z(h["d"])))
           .polyline([(1.6 * s, 0), (-1.2 * s, 1.6), (-1.2 * s, -1.6)]).close().extrude(0.5))
    return cap.cut(tri)


def rec_cap():
    r = C.REC
    hd = REC_HEAD
    head = slot_x(r["y"], hd["d"], OUT_X1 + 0.3, OUT_X1 + 0.3 + hd["proud"], hd["len"], hd["w"])
    head = head.faces(">X").edges().fillet(0.5)
    stem = slot_x(r["y"], r["d"], IN_X1 + 0.15, OUT_X1 + 0.31, r["len"], r["w"] - 0.4)
    cap = head.union(stem)
    xo = OUT_X1 + 0.3 + hd["proud"]
    for k in range(9):
        y = r["y"] - 5.6 + k * 1.4
        cap = cap.cut(box(xo - 0.35, xo + 0.1, y - 0.3, y + 0.3, hd["d"] - 4, hd["d"] + 4))
    return cap


def slider_knob():
    sl, hd = SLIDER, SLI_HEAD
    y = C.SLIDER_ON_Y
    stem = box(IN_X1 - 0.4, OUT_X1 + 0.25, y - 1.3, y + 1.3, sl["d"] - 1.2, sl["d"] + 1.2)
    head = box(OUT_X1 + 0.2, OUT_X1 + 0.2 + hd["proud"], y - hd["h"] / 2, y + hd["h"] / 2,
               sl["d"] - hd["w"] / 2, sl["d"] + hd["w"] / 2).edges("|X").fillet(1.0)
    k = stem.union(head)
    xo = OUT_X1 + 0.2 + hd["proud"]
    for dy in (-1.4, 0.0, 1.4):
        k = k.cut(box(xo - 0.35, xo + 0.1, y + dy - 0.25, y + dy + 0.25, sl["d"] - 4, sl["d"] + 4))
    return k


def motor():
    m = MOTOR
    return cyl_z(m["x"], m["y"], D_BACK_IN - m["h"], D_BACK_IN, m["dia"])


def reference():
    r = C.reference()
    r["Vibrationsmotor"] = motor()
    return r


if __name__ == "__main__":
    import os
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
    fs, bc = front_shell(), back_cover()
    parts = {"Frontschale": fs, "Rueckdeckel": bc, "Taste_Hoch": nav_cap("UP"), "Taste_Runter": nav_cap("DOWN"),
             "Taste_REC": rec_cap(), "Schieber": slider_knob(), "Lichtleiter": C.light_guide(),
             "Schrauben": C.screws(), "Vibrationsmotor": motor()}
    for n, p in parts.items():
        cq.exporters.export(p, f"{out}/Cerebro_RevD_{n}.stl", tolerance=0.02, angularTolerance=0.15)
    for n, p in (("Frontschale", fs), ("Rueckdeckel", bc)):
        up, lo = C.split(p)
        cq.exporters.export(up, f"{out}/d_{n}_oben.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(lo, f"{out}/d_{n}_unten.stl", tolerance=0.02, angularTolerance=0.15)
    ref = reference()
    comp = None
    for n, p in ref.items():
        if n in ("Akku_Platzhalter", "Lautsprecher_Bauraum", "Display_Panel", "Fensterscheibe", "Vibrationsmotor"):
            continue
        comp = p if comp is None else comp.union(p)
    cq.exporters.export(comp, f"{out}/d_board.stl", tolerance=0.03, angularTolerance=0.2)
    asm = cq.Assembly(name="Cerebro_RevD")
    for n, p in parts.items():
        asm.add(p, name=n)
    for n, p in ref.items():
        asm.add(p, name="REF_" + n, color=cq.Color(0.1, 0.5, 0.2, 1))
    asm.export(f"{out}/Cerebro_RevD_Baugruppe.step")
    print("ok")
