"""Cerebro Rev K: Bauraumstudie mit Display GDEY029T94 (Querformat), Entscheidung STOPP 2.

Koordinaten in mm, Ursprung wie im STEP der Hauptplatine:
  x  Höhe:  0..34 Hauptplatine, x = 34 oben (J1, Akku- und Lautsprecherstecker, Antenne),
            x = 0 unten (Board-Taster BOOT und PWR, microSD-Schlitz)
  y  Breite: -4 links (USB-C) .. 43,8 Ende der Hauptplatine .. 79,9 Ende des Displays
  z  Tiefe: 0 = Rückseite der Hauptplatine, + nach hinten, - zum Betrachter

Alle Maße stammen aus STEP, Zeichnung oder Datenblatt. NICHTS davon ist nachgemessen.
Aufruf: python bauraum.py [--export]   (mit --export: STEP nach out/, Bilder nach ../bilder/)
"""

import sys
from dataclasses import dataclass

import cadquery as cq

# --- Hauptplatine: Hüllquader aus dem STEP (x0, x1, y0, y1, z0, z1), nicht nachgemessen ---
BOARD = {
    "platine": (0, 34, -4, 43.8, -1.0, 0),
    "fpc_buchse": (8.9, 25.1, 9.93, 15.18, -3.0, -1.0),
    "touch_buchse": (26.42, 33.62, 13.8, 19.05, -3.0, -1.0),
    "j1_buchse": (26.35, 33.45, 10.5, 26.24, 0, 9.0),
    "taster_boot": (-0.55, 3.45, 13.7, 18.3, -0.5, 3.3),
    "taster_pwr": (-0.55, 3.45, 3.2, 7.8, -0.5, 3.3),
    "j6_akku": (30, 34, 0.7, 8.3, 0, 5.5),
    "j2_lautsprecher": (30, 34, 27.6, 35.2, 0, 5.5),
    "microsd": (0.18, 15.18, 20.61, 36.71, 0, 1.85),
    "usb_c": (11.21, 22.75, -4.0, 3.2, -1.62, 1.56),
    "mikrofon": (25, 27.6, -3.7, -0.3, 0, 1.0),
    "antenne": (26.68, 32.83, 36.6, 38.58, 0, 1.0),
    "esp32": (17.43, 24.61, 21.85, 29.03, 0, 0.88),
    "spule_l1": (17.45, 21.45, 30.9, 35.3, 0, 2.8),
}

# --- Display GDEY029T94, Datenblatt S. 7, nicht nachgemessen ---
PANEL_L, PANEL_H, PANEL_T = 79.0, 36.7, 1.2
ACTIVE_L, ACTIVE_H = 66.896, 29.056
# Mitte der Flexleitung 11,50 + 6,25 über der Unterkante, muss auf die Buchsenmitte x = 17,0 treffen
PANEL_X0 = 17.0 - 17.75
PANEL_Y0 = 0.9                      # Glaskante, wenn die Flexleitung wie heute gefaltet ist
PANEL_Z1 = -3.2                     # Rückseite: 0,2 über der FPC-Buchse
PANEL_Z0 = PANEL_Z1 - PANEL_T
DISPLAY = {
    "display": (PANEL_X0, PANEL_X0 + PANEL_H, PANEL_Y0, PANEL_Y0 + PANEL_L, PANEL_Z0, PANEL_Z1),
    # Faltung: 1,3 vor der Glaskante, 2,6 hoch (wie im STEP des alten Panels)
    "flexleitung": (17 - 7.7, 17 + 7.7, PANEL_Y0 - 1.3, PANEL_Y0, PANEL_Z0, PANEL_Z0 + 2.6),
}
# Sichtbare Fläche: 9,1 Rand an der Seite der Flexleitung, 3,82 unten
ACTIVE = (PANEL_X0 + 3.82, PANEL_X0 + 3.82 + ACTIVE_H, PANEL_Y0 + 9.104, PANEL_Y0 + 9.104 + ACTIVE_L)

# Sperrzone Antenne: Hüllquader plus 4 mm; das Display davor ist unvermeidbar (Empfang messen)
KEEPOUT = (26.68 - 4, 40.0, 36.6 - 4, 38.58 + 4, -1.0, 40.0)

GAP = 0.3
WALL_FRONT, WALL_BACK, WALL_SIDE, FRONT_GAP = 1.4, 1.6, 2.0, 0.2
INNER_X = (PANEL_X0, PANEL_X0 + PANEL_H)
BESIDE_Y = (43.8 + GAP, PANEL_Y0 + PANEL_L)        # Raum neben der Hauptplatine
SWELL = 1.10                                         # Quellreserve der Zelle in der Dicke

# Zellen mit Schutzplatine (Packmaß): Dicke, Höhe (x), Breite (y), mAh. Quellen in ../README.md
CELLS = {
    "LP103035": (10.5, 31.0, 37.5, 1050),   # Akyga, Datenblatt (Höchstmaß)
    "803035": (8.5, 31.0, 37.5, 900),       # Ampul, Nennmaß plus Aufschlag wie Akyga (Annahme)
    "602535": (6.5, 26.0, 37.5, 500),       # Ampul, wie oben
    "LP613381": (6.6, 34.0, 83.5, 2100),    # Akyga, Datenblatt (Höchstmaß)
}


@dataclass
class Variant:
    key: str
    title: str
    cell: str
    db_z0: float                    # Unterseite der Zusatzplatine
    db_t: float = 0.8
    place: str = "neben"            # Lage der Zelle: neben, unter, hinter
    j1: str = "stecken"
    stub: float = 0.0               # Lötstifte über der Zusatzplatine (über J1)
    db_y: tuple = (-3.9, 79.9)
    rejected: str = ""              # bekannter Grund, warum die Variante ausscheidet


J1_TOP = BOARD["j1_buchse"][5]
TLW = 1.52                          # Träger der flachen Stiftleiste Samtec TLW-106-05-G-D

VARIANTS = [
    Variant("a_stecken", "A: Akku neben der Platine, Zusatzplatine auf J1 gesteckt", "LP103035",
            db_z0=J1_TOP + TLW, stub=0.8),
    Variant("b_ohne_traeger", "B: wie A, Kunststoffträger der Stiftleiste entfernt", "LP103035",
            db_z0=J1_TOP + 0.1, stub=0.8),
    Variant("c_flach", "C: J1 ausgelötet, Zusatzplatine flach aufgelötet", "803035",
            db_z0=3.6, j1="ausgelötet", db_y=(-3.9, 43.8)),
    Variant("d_unter", "D: Akku hinter der Platine (wie Rev J)", "602535",
            db_z0=J1_TOP + TLW, stub=0.8, place="unter",
            rejected="Zelle mit Schutzplatine passt nicht zwischen J1 und Antenne, nur 500 mAh"),
    Variant("e_hinten", "E: großer flacher Akku hinter allem", "LP613381",
            db_z0=J1_TOP + TLW, stub=0.8, place="hinter", rejected="Akku liegt über der Antenne, sehr dick"),
]


def box(x0, x1, y0, y1, z0, z1):
    return cq.Workplane("XY").box(x1 - x0, y1 - y0, z1 - z0, centered=False).translate((x0, y0, z0))


def cell_box(v):
    t, h, w, _ = CELLS[v.cell]
    if v.place == "neben":
        y0, x0, z0 = BESIDE_Y[0], INNER_X[0] + 0.2, PANEL_Z1 + GAP   # unten; oben bleibt ein Streifen
    elif v.place == "unter":
        y0, x0, z0 = -3.7, 0.2, 3.6
    else:
        y0, x0, z0 = -3.7, INNER_X[0] + (PANEL_H - h) / 2, v.db_z0 + v.db_t + v.stub + GAP
    return x0, x0 + h, y0, y0 + w, z0, z0 + t * SWELL


def db_parts(v):
    """Bauteile an der Unterseite der Zusatzplatine und lose Teile (Hüllquader)."""
    z, top = v.db_z0, INNER_X[1] + 0.05

    def switch(y):                   # Panasonic EVQ-P7 seitlich, 4,7 mit Pins x 3,55 x 1,35; Stößel 0,65
        return top - 3.55, top + 0.65, y - 2.35, y + 2.35, z - 1.35, z

    p = {
        "schieber": (25.0, 32.7, -4.0, -0.5, z - 1.4, z),     # Alps SSSS811101, links oben
        "haptiktreiber": (6.0, 11.0, 24.0, 27.1, z - 1.1, z),
    }
    if v.j1 == "stecken":
        # A: HOCH und RUNTER flach über J1, REC rechts der Antenne. B: über J1 kein Platz, alle rechts
        up, down, rec = (10.8, 24.8, 58.0) if v.db_z0 - 1.35 > J1_TOP else (46.0, 60.0, 74.0)
        p |= {
            "taster_hoch": switch(up), "taster_runter": switch(down), "taster_rec": switch(rec),
            "led": (top - 1.2, top, rec + 5.0, rec + 6.7, z - 0.6, z),
            "loetstifte": (27.36, 32.44, 11.0, 25.7, z + v.db_t, z + v.db_t + v.stub),
            "lautsprecher": (5.0, 20.0, 5.0, 16.0, 4.0, 7.5),
            # LRA Vybronics VLV041235L 12 x 4 x 3,5 mit Klebeband, im Streifen neben dem Akku
            "motor": (31.0, 35.5, 67.5, 80.0, 0.0, 4.4),
        }
        if z - TLW >= J1_TOP - 0.01:
            p["stiftleiste"] = (27.36, 32.44, 10.75, 25.99, z - TLW, z)
    else:                            # zwischen den 5,5 hohen Steckern J6 und J2
        p |= {
            "taster_hoch": switch(11.2), "taster_runter": switch(24.7),
            "taster_rec": switch(58.0), "led": (top - 1.2, top, 63.0, 64.7, z - 0.6, z),
            "motor": (31.0, 35.5, 67.5, 80.0, 0.0, 4.4),
            "lautsprecher": (5.0, 20.0, 5.0, 16.0, 1.9, 5.4),
        }
    return p


def wall_parts(v, back):
    """Teile in der Rückwand unten: drei Ladekontakte und zwei Magnete 5 x 2 (Lage für das Dock)."""
    y = (58.0, 62.5, 67.0)
    p = {f"kontakt_{i}": (0.6, 3.8, c - 1.6, c + 1.6, back - WALL_BACK, back) for i, c in enumerate(y)}
    for n, c in (("magnet_links", 48.5), ("magnet_rechts", 76.5)):
        p[n] = (0.0, 5.0, c - 2.5, c + 2.5, back - WALL_BACK, back)
    return p


def build(v):
    b = {k: box(*d) for k, d in {**BOARD, **DISPLAY}.items() if not (k == "j1_buchse" and v.j1 != "stecken")}
    db = box(*INNER_X, *v.db_y, v.db_z0, v.db_z0 + v.db_t)
    if v.j1 != "stecken":                                 # eigene kleine Platine für REC und LED, mit Litzen
        db = db.union(box(31.2, INNER_X[1], 54.0, 66.0, v.db_z0, v.db_z0 + v.db_t))
    db = db.cut(box(*KEEPOUT))
    c = cell_box(v)
    if v.j1 != "stecken":                                 # Ausschnitte für die 5,5 hohen Stecker
        for k in ("j6_akku", "j2_lautsprecher"):
            x0, x1, y0, y1, *_ = BOARD[k]
            db = db.cut(box(x0 - GAP, 40, y0 - GAP, y1 + GAP, -10, 40))
        for k in ("lautsprecher",):                       # höher als die Ebene der Platine
            x0, x1, y0, y1, *_ = db_parts(v)[k]
            db = db.cut(box(x0 - GAP, x1 + GAP, y0 - GAP, y1 + GAP, -10, 40))
    b["zusatzplatine"] = db
    b.update({k: box(*d) for k, d in db_parts(v).items()})
    b["akku"] = box(*c)
    return b


ALLOWED = {frozenset(p) for p in (("platine", "usb_c"), ("platine", "taster_boot"), ("platine", "taster_pwr"),
                                  ("fpc_buchse", "touch_buchse"), ("flexleitung", "usb_c"))}


def touches(p, q):
    return all(getattr(p, a + "min") < getattr(q, a + "max") and getattr(q, a + "min") < getattr(p, a + "max")
               for a in "xyz")


def check(v, solids):
    probs, names = [], sorted(solids)
    bbs = {k: s.val().BoundingBox() for k, s in solids.items()}
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            if frozenset((a, b)) in ALLOWED:
                continue
            if not touches(bbs[a], bbs[b]):               # spart fast alle Schnittkörper
                continue
            vol = solids[a].intersect(solids[b]).val()
            vol = vol.Volume() if vol else 0
            if vol > 0.01:
                probs.append(f"Kollision {a} / {b}: {vol:.2f} mm³")
    ko = box(*KEEPOUT)
    for k in solids:
        if k in BOARD or k in DISPLAY or k == "j1_buchse":
            continue
        s = solids[k].intersect(ko).val()
        if s and s.Volume() > 0.01:
            probs.append(f"{k} liegt in der Antennen-Sperrzone")
    h = CELLS[v.cell][1]
    if h > PANEL_H:
        probs.append("Zelle ist höher als das Display")
    return probs


def envelope(solids):
    # Lötstifte und Stößel enden in Taschen der Wand und zählen nicht zum Hüllmaß
    bb = [s.val().BoundingBox() for k, s in solids.items() if k != "loetstifte"]
    lo = [min(getattr(b, a + "min") for b in bb) for a in "xyz"]
    hi = [max(getattr(b, a + "max") for b in bb) for a in "xyz"]
    hi[0] = INNER_X[1]
    return ((lo[0] - GAP - WALL_SIDE, hi[0] + GAP + WALL_SIDE),
            (lo[1] - WALL_SIDE + 0.5, hi[1] + GAP + WALL_SIDE),   # USB-C liegt bündig in der dünneren Wand
            (PANEL_Z0 - FRONT_GAP - WALL_FRONT, hi[2] + GAP + WALL_BACK))


def main():
    ok = True
    print("Variante | breit x hoch x dick (mm) | Volumen (cm³) | Zelle | mAh | mAh/cm³")
    for v in VARIANTS:
        s = build(v)
        probs = check(v, s)
        e = envelope(s)
        d = [hi - lo for lo, hi in e]
        vol = d[0] * d[1] * d[2] / 1000
        mah = CELLS[v.cell][3]
        print(f"{v.title} | {d[1]:.1f} x {d[0]:.1f} x {d[2]:.1f} | {vol:.1f} | {v.cell} | {mah} | {mah / vol:.1f}")
        for p in probs:
            print("   !", p)
        if v.rejected:
            print("   verworfen:", v.rejected)
        ok &= bool(v.rejected) or not probs
        if "--export" in sys.argv:
            export(v, s, e)
    sys.exit(0 if ok else 1)


LABELS = {"taster_hoch": "HOCH", "taster_runter": "RUNTER", "taster_rec": "REC", "schieber": "Ein/Aus", "motor": "Motor",
          "taster_boot": "BOOT", "taster_pwr": "PWR", "j1_buchse": "J1", "akku": "Akku",
          "antenne": "Ant.", "usb_c": "USB-C", "microsd": "microSD", "j6_akku": "J6", "j2_lautsprecher": "J2",
          "mikrofon": "Mikro", "magnet_links": "M", "magnet_rechts": "M", "kontakt_1": "Laden", "lautsprecher": "Lautspr."}


def export(v, solids, e):
    import os
    from pathlib import Path
    here = Path(__file__).parent
    os.makedirs(here / "out", exist_ok=True)
    asm = cq.Assembly(name=f"rev_k_{v.key}")
    solids = solids | {k: box(*d) for k, d in wall_parts(v, e[2][1]).items()}
    for k, s in solids.items():
        asm.add(s, name=k)
    asm.export(str(here / "out" / f"bauraum_{v.key}.step"))

    if v.rejected:
        return
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.patches import Rectangle
    fig, (a1, a2) = plt.subplots(2, 1, figsize=(10, 8), gridspec_kw={"height_ratios": [44, 26]})
    for k, s in solids.items():
        b = s.val().BoundingBox()
        color, alpha = "#777777", 0.15
        if k == "akku":
            color, alpha = "#c0392b", 0.30
        elif k == "zusatzplatine":
            color, alpha = "#3a7d44", 0.25
        elif k == "display":
            color, alpha = "#111111", 0.05
        elif k not in BOARD and k not in DISPLAY:
            color, alpha = "#2c6fbb", 0.55
        a1.add_patch(Rectangle((b.ymin, b.xmin), b.ylen, b.xlen, fc=color, alpha=alpha, ec=color))
        a2.add_patch(Rectangle((b.ymin, b.zmin), b.ylen, b.zlen, fc=color, alpha=alpha, ec=color))
        if k in LABELS:
            a1.text(b.ymin + b.ylen / 2, b.xmin + b.xlen / 2, LABELS[k], ha="center", va="center", fontsize=7)
    x0, x1, y0, y1 = ACTIVE
    a1.add_patch(Rectangle((y0, x0), y1 - y0, x1 - x0, fill=False, ec="k", lw=1, ls=":"))
    a1.text(y1 - 0.5, x0 + 0.5, "sichtbare Fläche", ha="right", fontsize=6)
    k = KEEPOUT
    a1.add_patch(Rectangle((k[2], k[0]), k[3] - k[2], k[1] - k[0], fill=False, ls="--", ec="#c0392b"))
    a1.add_patch(Rectangle((e[1][0], e[0][0]), e[1][1] - e[1][0], e[0][1] - e[0][0], fill=False, ec="k", lw=1.4))
    a2.add_patch(Rectangle((e[1][0], e[2][0]), e[1][1] - e[1][0], e[2][1] - e[2][0], fill=False, ec="k", lw=1.4))
    for a, lim in ((a1, e[0]), (a2, e[2])):
        a.set_aspect("equal")
        a.set_xlim(e[1][0] - 2, e[1][1] + 2)
        a.set_ylim(lim[0] - 2, lim[1] + 2)
        a.grid(True, lw=0.2)
    a1.set_title(f"{v.title}\nVorderansicht, durchsichtig (mm)", fontsize=9)
    a2.set_title(f"Schnitt von unten, Display unten; Dicke {e[2][1] - e[2][0]:.1f} mm", fontsize=9)
    fig.tight_layout()
    fig.savefig(here.parent / "bilder" / f"bauraum_{v.key}.png", dpi=100)
    plt.close(fig)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
