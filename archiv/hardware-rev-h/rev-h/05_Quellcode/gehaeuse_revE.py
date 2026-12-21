"""Cerebro Gehaeuse Rev E: Rev D + mittige Tasten, Innenleben (Taster, Tasterboecke, Motor, Treiber, Akku,
Akkufuehrung, LED), Kabelwege. Koordinaten: X = Xf, Y = Yf, Z = -D.
Annahme [O]: Pin 1 von J1 liegt bei Xf 2,83 / Yf 28,72 (ungerade Pins Spalte Xf 2,83, gerade Xf 5,37).
"""
import json
import cadquery as cq
import gehaeuse_revC as C
import gehaeuse_revD as Dd
from gehaeuse_revC import rrect, box, cyl_x, cyl_z, z, slot_x, OUT_X0, OUT_X1, IN_X0, IN_X1, D_BACK_IN, SLIDER

# --- Lage Bedienelemente (so mittig wie Platine erlaubt; Geraetemitte Yf 24,4) ---
C.NAV = {"UP": 29.4, "DOWN": 18.9}      # oben begrenzt durch MX-Stecker (Yf 31,6)
C.NAV_D = 7.5                           # Stoesselachse = Taster-Betaetiger
C.REC = dict(y=26.0, d=7.95, len=10.0, w=3.4)   # unten begrenzt durch BOOT (Yf 22,3), auf TF-Halter
Dd.NAV_HEAD.update(d=6.9)
Dd.REC_HEAD.update(d=6.9)
Dd.MOTOR.update(h=2.5)                  # Vybronics VC0825B002F: Ø8 x 2,5

# Taster E-Switch TL6340AF160Q: 3,85 (L) x 2,90 (W) x 2,00 (H), seitlich, IP67 [Masse lt. Distributor]
SW = dict(L=3.85, body=2.4, act=0.5, H=2.0, act_w=1.6, act_h=1.0)
BLOCK_H = 2.0
PADS = {"GPIO1": (2.83, 28.72), "VSYS": (5.37, 28.72), "GPIO2": (2.83, 26.18), "3V3": (5.37, 26.18),
        "GPIO3": (2.83, 23.64), "GND": (5.37, 23.64), "GPIO19": (2.83, 21.10), "GPIO48": (5.37, 21.10),
        "GPIO20": (2.83, 18.56), "GPIO47": (5.37, 18.56), "GPIO43": (2.83, 16.02), "GPIO44": (5.37, 16.02)}
D_PCB_B = 4.5
LG_END = 2.2                            # Lichtleiter endet hier, LED 0603 dahinter
DRIVER = (23.0, 28.8, 1.0, 5.0, 7.0, 9.0)   # Schrumpfschlauch-Paket AO3400A + Diode + 2 R
AKKU_X1 = 30.4                          # Akku max. 20,7 x 34 x 6,0 (BOOT/PWR-Taster rechts bis D 7,8)
TAPE = 0.3                              # doppelseitiges Klebeband Akku


def front_shell():
    return C.front_shell()


def back_cover():
    c = Dd.back_cover()
    # Akkufuehrung: 4 Eckwinkel 0,8 x 3,0, 1,5 hoch, 0,3 Luft um Akku
    x0, x1, y0, y1 = 9.7 - 0.3, AKKU_X1 + 0.3, 7.5 - 0.3, 41.5 + 0.3
    t, L, h = 0.8, 3.0, 1.5
    d0, d1 = D_BACK_IN - h, D_BACK_IN + 0.01
    for (cx, sx) in ((x0, -1), (x1, 1)):
        for (cy, sy) in ((y0, -1), (y1, 1)):
            xo, yo = cx + sx * t, cy + sy * t
            xa, xb = sorted((cx, xo)); ya, yb = sorted((yo, yo - sy * L))
            c = c.union(box(xa, xb, ya, yb, d0, d1))
            xa, xb = sorted((xo, xo - sx * L)); ya, yb = sorted((cy, yo))
            c = c.union(box(xa, xb, ya, yb, d0, d1))
    return c


def switch_left(y):
    a0 = -0.1                                          # Betaetiger-Spitze
    body = box(a0 + SW["act"], a0 + SW["act"] + SW["body"], y - SW["L"] / 2, y + SW["L"] / 2,
               D_PCB_B + BLOCK_H, D_PCB_B + BLOCK_H + SW["H"])
    act = box(a0, a0 + SW["act"] + 0.01, y - SW["act_w"] / 2, y + SW["act_w"] / 2,
              C.NAV_D - SW["act_h"] / 2, C.NAV_D + SW["act_h"] / 2)
    return body.union(act)


def block_left(y):
    b = box(0.2, 3.6, y - 2.1, y + 2.1, D_PCB_B + 0.01, D_PCB_B + BLOCK_H)
    # Unterseite: Kanal 2,2 breit, 1,4 tief ueber der Padspalte Xf 2,83 (Loetstellen + Litzen)
    return b.cut(box(2.83 - 1.1, 2.83 + 1.1, y - 3, y + 3, D_PCB_B - 0.1, D_PCB_B + 1.4))


def switch_right():
    y, a1 = C.REC["y"], 34.8
    d0 = 6.35 + 0.6
    body = box(a1 - SW["act"] - SW["body"], a1 - SW["act"], y - SW["L"] / 2, y + SW["L"] / 2, d0, d0 + SW["H"])
    act = box(a1 - SW["act"] - 0.01, a1, y - SW["act_w"] / 2, y + SW["act_w"] / 2,
              C.REC["d"] - SW["act_h"] / 2, C.REC["d"] + SW["act_h"] / 2)
    return body.union(act)


def block_right():
    y = C.REC["y"]
    return box(31.9, 34.3, y - 2.1, y + 2.1, 6.36, 6.95)


def nav_cap(name):
    cap = Dd.nav_cap(name)
    # Stoessel bis X -0,2 verlaengern (0,1 Luft zum Betaetiger)
    return cap.union(cyl_x(C.NAV[name], C.NAV_D, -0.3, -0.2, 2.6))


def rec_cap():
    r = C.REC
    cap = Dd.rec_cap()
    return cap.union(slot_x(r["y"], r["d"], IN_X1 - 0.0, IN_X1 + 0.2, r["len"], r["w"] - 0.4))


def light_guide():
    return cyl_z(C.LED[0], C.LED[1], C.D_FRONT_OUT, LG_END, 1.7)


def led():
    x, y = C.LED
    return box(x - 0.8, x + 0.8, y - 0.4, y + 0.4, LG_END + 0.05, LG_END + 0.65)


def driver():
    x0, x1, y0, y1, d0, d1 = DRIVER
    return box(x0, x1, y0, y1, d0, d1).edges("|Z").fillet(0.8)


def battery():
    return box(9.7, AKKU_X1, 7.5, 41.5, 7.3, D_BACK_IN - TAPE)


def tape():
    return box(11.0, 30.4, 9.0, 40.0, D_BACK_IN - TAPE, D_BACK_IN)


def motor():
    return Dd.motor()


def reference():
    r = C.reference()
    for k in [k for k in r if k.startswith("Taster_")] + ["Akku_Platzhalter"]:
        r.pop(k, None)
    return r


# --- Kabelwege: Punkte (Xf, Yf, D, Ebene) ; Ebene: p = Platine, c = Rueckdeckel (Motor) ---
def P(n, d=D_PCB_B):
    return [PADS[n][0], PADS[n][1], d, "p"]


SWL = {k: (1.4, C.NAV[k]) for k in C.NAV}
MX, MY, MD = Dd.MOTOR["x"], Dd.MOTOR["y"], D_BACK_IN - 1.25
DRV_C = ((DRIVER[0] + DRIVER[1]) / 2, (DRIVER[2] + DRIVER[3]) / 2, (DRIVER[4] + DRIVER[5]) / 2)
LEDP = (C.LED[0], C.LED[1], LG_END + 0.35)
WIRES = [
    {"name": "GPIO1 → Taster HOCH", "col": "#f3c32f", "pts": [P("GPIO1"), [2.83, 28.72, 5.3, "p"], [1.6, 29.4 - 1.5, 6.3, "p"], [1.6, 29.4 - 1.2, 6.9, "p"]]},
    {"name": "GPIO2 → Taster RUNTER", "col": "#f3c32f", "pts": [P("GPIO2"), [2.83, 26.18, 5.3, "p"], [3.9, 22.0, 6.2, "p"], [3.4, 20.6, 7.0, "p"], [3.0, 20.2, 7.2, "p"]]},
    {"name": "GND → Taster HOCH/RUNTER (Brücke)", "col": "#151515", "pts": [P("GND"), [5.37, 23.64, 6.0, "p"], [4.2, 23.6, 8.9, "p"], [3.0, 26.8, 8.9, "p"], [2.6, 29.4 + 1.3, 8.6, "p"]]},
    {"name": "GND → Taster RUNTER", "col": "#151515", "pts": [[4.2, 23.6, 8.9, "p"], [3.0, 21.0, 8.9, "p"], [2.6, 18.9 - 1.3, 8.6, "p"]]},
    {"name": "GPIO3 → Taster REC", "col": "#ff5a1f", "pts": [P("GPIO3"), [2.83, 23.64, 5.3, "p"], [6.4, 22.6, 7.6, "p"], [6.4, 14.0, 10.6, "p"], [6.8, 6.4, 10.6, "p"], [20.0, 6.4, 10.8, "p"], [32.6, 6.2, 10.4, "p"], [33.2, 20.0, 10.4, "p"], [33.2, 25.4, 9.4, "p"]]},
    {"name": "GND → Treiber → Taster REC", "col": "#151515", "pts": [P("GND"), [5.37, 23.64, 5.6, "p"], [7.0, 22.4, 8.0, "p"], [7.0, 14.0, 11.2, "p"], [7.4, 5.8, 11.2, "p"], [DRV_C[0] - 2.0, 4.6, 9.4, "p"], [DRV_C[0] + 2.5, 5.6, 10.0, "p"], [32.0, 5.6, 11.0, "p"], [32.6, 20.0, 11.0, "p"], [33.2, 26.6, 9.4, "p"]]},
    {"name": "GPIO44 → Gate (Treiber)", "col": "#3d7bd8", "pts": [P("GPIO44"), [5.37, 16.02, 5.4, "p"], [7.6, 14.5, 8.4, "p"], [7.8, 6.8, 9.6, "p"], [DRV_C[0] - 2.6, 3.4, 8.4, "p"]]},
    {"name": "3V3 → Motor +", "col": "#e3312b", "pts": [P("3V3"), [5.37, 26.18, 5.4, "p"], [7.6, 25.6, 8.4, "p"], [8.2, 24.4, 10.6, "p"], [MX + 2.6, MY + 1.8, MD, "c"]]},
    {"name": "Treiber Drain → Motor −", "col": "#8a8f98", "pts": [[DRV_C[0] - 2.0, 2.4, 8.2, "p"], [12.0, 5.0, 11.0, "p"], [8.4, 9.0, 11.6, "p"], [8.4, 16.0, 12.0, "c"], [MX + 2.4, MY - 2.4, MD, "c"]]},
    {"name": "3V3 → R 100 Ω → LED (Anode)", "col": "#e3312b", "pts": [P("3V3"), [5.37, 26.18, 6.2, "p"], [6.2, 27.5, 9.2, "p"], [6.4, 40.0, 10.4, "p"], [8.0, 42.0, 10.6, "p"], [26.6, 42.0, 10.6, "p"], [27.4, 45.6, 9.2, "p"], [27.4, 48.6, 6.0, "p"], [27.4, 48.6, 2.6, "p"], [LEDP[0] - 0.6, LEDP[1] + 0.4, LEDP[2], "p"]]},
    {"name": "GPIO43 → LED (Kathode, aktiv LOW)", "col": "#f5f5f5", "pts": [P("GPIO43"), [2.83, 16.02, 5.4, "p"], [6.0, 15.6, 9.0, "p"], [5.8, 27.5, 9.8, "p"], [5.9, 40.0, 11.0, "p"], [7.6, 42.6, 11.2, "p"], [27.0, 42.6, 11.2, "p"], [28.2, 45.6, 9.6, "p"], [28.2, 48.6, 6.0, "p"], [28.2, 48.6, 2.6, "p"], [LEDP[0] + 0.6, LEDP[1] + 0.4, LEDP[2], "p"]]},
]

BOM = [
    ["Seitentaster (3x)", "E-Switch TL6340AF160Q", "IP67, seitlich betätigt, 160 gf, 2,90 × 3,85 × 2,00 mm", "DigiKey 141-TL6340AF160QCT-ND"],
    ["Ersatz Taster", "Panasonic EVQ-P7L01P", "seitlich, 160 gf, 3,5 × 2,9 × 1,35 mm, Gull-Wing", "DigiKey P16769CT-ND"],
    ["Vibrationsmotor", "Vybronics VC0825B002F", "ERM Ø 8 mm, 3 V, Litzen", "DigiKey 1670-VC0825B002F-ND"],
    ["MOSFET", "AO3400A (SOT-23)", "N-Kanal Logic-Level", "z. B. LCSC/DigiKey"],
    ["Freilaufdiode", "1N4148W (SOD-123)", "parallel zum Motor, Kathode an +", ""],
    ["Widerstände", "100 Ω (Gate), 4,7 kΩ (Gate-Pulldown), 100 Ω (LED)", "0603 oder 0805", ""],
    ["Kondensator", "100 nF", "parallel zum Motor", ""],
    ["LED", "0603 weiß (oder Farbe nach Variante)", "hinter Lichtleiter Ø 1,7", ""],
    ["Litze", "Kupferlackdraht 0,2 mm oder Kynar AWG30", "Signalleitungen; AWG28 für 3V3/GND", ""],
    ["Schrauben", "M2 × 14 ISO 7380, Edelstahl, 4x", "durch Deckel und Platine in die Bosse", ""],
    ["Dichtung", "Silikon-Rundschnur Ø 1,0 mm, ca. 170 mm", "Nut im Rückdeckel", ""],
    ["O-Ringe", "1,8 × 0,6 mm (Stößel Hoch/Runter), 4 Unterlegringe M2", "", ""],
    ["Klebeband", "doppelseitig 0,3 mm (Akku), Kapton (Isolierung)", "", ""],
    ["Kleber", "2K-Epoxid (Tasterböcke, Motor), UV-Kleber (Scheibe, Lichtleiter)", "", ""],
]


if __name__ == "__main__":
    import os
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
    fs, bc = front_shell(), back_cover()
    parts = {"Frontschale": fs, "Rueckdeckel": bc, "Taste_Hoch": nav_cap("UP"), "Taste_Runter": nav_cap("DOWN"),
             "Taste_REC": rec_cap(), "Schieber": Dd.slider_knob(), "Lichtleiter": light_guide(), "Schrauben": C.screws()}
    inner = {"Taster_Hoch": switch_left(C.NAV["UP"]), "Taster_Runter": switch_left(C.NAV["DOWN"]),
             "Taster_REC": switch_right(), "Tasterbock_Hoch": block_left(C.NAV["UP"]),
             "Tasterbock_Runter": block_left(C.NAV["DOWN"]), "Tasterbock_REC": block_right(),
             "Vibrationsmotor": motor(), "Treiber": driver(), "Akku": battery(), "Klebeband": tape(), "LED": led()}
    for n, p in {**parts, **inner}.items():
        cq.exporters.export(p, f"{out}/Cerebro_RevE_{n}.stl", tolerance=0.02, angularTolerance=0.15)
    for n, p in (("Frontschale", fs), ("Rueckdeckel", bc)):
        up, lo = C.split(p)
        cq.exporters.export(up, f"{out}/e_{n}_oben.stl", tolerance=0.02, angularTolerance=0.15)
        cq.exporters.export(lo, f"{out}/e_{n}_unten.stl", tolerance=0.02, angularTolerance=0.15)
    ref = reference()
    comp = None
    for n, p in ref.items():
        if n in ("Lautsprecher_Bauraum", "Display_Panel", "Fensterscheibe"):
            continue
        comp = p if comp is None else comp.union(p)
    cq.exporters.export(comp, f"{out}/e_board.stl", tolerance=0.03, angularTolerance=0.2)
    json.dump({"wires": WIRES, "bom": BOM, "pads": PADS}, open(f"{out}/e_wiring.json", "w"), ensure_ascii=False)
    asm = cq.Assembly(name="Cerebro_RevE")
    for n, p in {**parts, **inner}.items():
        asm.add(p, name=n)
    for n, p in ref.items():
        asm.add(p, name="REF_" + n, color=cq.Color(0.1, 0.5, 0.2, 1))
    asm.export(f"{out}/Cerebro_RevE_Baugruppe.step")
    print("ok")
