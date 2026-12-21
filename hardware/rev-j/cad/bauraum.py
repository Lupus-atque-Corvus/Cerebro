"""Cerebro Rev J: Bauraumstudie für Zusatzplatine, Akku und Gehäuse (Roadmap H1).

Koordinaten wie im STEP des S/W-Boards (Waveshare ESP32-S3-ePaper-1.54, Stand 20250818):
  x 0..34    Platinenbreite; x = 0 ist die Kante mit BOOT, PWR und microSD,
             x = 34 die Kante mit J1, Akku- und Lautsprecherstecker und Antenne
  y -4..43.8 Platinenlänge; y = -4 ist die USB-C-Kante, y = 43,8 die Lautsprecherseite
  z          Rückseite der Hauptplatine = 0, Bauteile hinten +z, Display vorn -z
Querformat (Rev J): x = 34 zeigt nach oben, USB-C nach links. Vorderansicht:
  L_x = y + 4 (0 links .. 47,8 rechts), L_y = x (0 unten .. 34 oben).
Umrechnung in Rev-H-Koordinaten: Xf = 34 - x, Yf = y + 4.

Die Maße der Hauptplatine sind Hüllquader aus dem STEP (eigene Messung, keine Herstellerdaten).
Bauteile der Zusatzplatine nach der Vorauswahl in ../README.md, Abschnitt 7.

Aufruf: python bauraum.py [--export]   (mit --export: STEP nach out/, Bilder nach ../bilder/)
"""

import sys
from dataclasses import dataclass

import cadquery as cq

# --- Hauptplatine (Hüllquader aus dem STEP: x0, x1, y0, y1, z0, z1) ---
BOARD = {
    "platine": (0, 34, -4, 43.8, -1.0, 0),
    "display": (1.1, 32.9, -0.52, 38.1, -4.5, -1.0),
    "j1_buchse": (26.35, 33.45, 10.5, 26.24, 0, 9.0),  # 2 x 6, 2,54 mm, SMD-Buchse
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
# Lautsprecher (Kaufteil am Kabel J2) im Vorderraum über dem Display, Lage wie Rev H
SPEAKER = (9.5, 24.5, 38.4, 45.0, -4.5, -1.0)
# Sperrzone Antenne: Hüllquader plus 4 mm, kein Kupfer, kein Akku, kein Motor
KEEPOUT = (26.68 - 4, 37.5, 36.6 - 4, 43.8, -5, 40)

# Zellen mit Schutzschaltung: Dicke, Breite, Länge, Kapazität (Angaben der Händler)
CELLS = {
    "602535": (6.0, 25, 35, 600),    # Ampul (EU), Schutzchip, 2- oder 3-polig
    "653040": (6.5, 30, 40, 800),    # Eremit, JST-PH 2.0, PCM 4,25 V / 2,65 V
    "803040": (8.0, 30, 40, 1000),   # Eremit, JST-PH 2.0
}

PCB_T = 1.0          # Zusatzplatine, FR4
GAP = 0.3            # Luft zwischen Teilen
WALL_FRONT, WALL_BACK, WALL_SIDE = 1.4, 1.6, 2.0
FRONT_GAP = 0.2      # Luft Frontwand zu Display
HEADER_T = 2.05      # Träger der SMD-Stiftleiste C55213917 (2 x 6, 2,54 mm)
DB_Z0 = 9.0 + HEADER_T  # Unterseite Zusatzplatine: J1 (9,0) plus Träger


@dataclass
class Variant:
    name: str
    title: str
    cell: str
    battery_xy: tuple     # x0, y0 der Zelle


VARIANTS = [
    Variant("platte", "P: Platte auf J1, Zelle 602535 darunter", "602535", (0.7, -3.7)),
    Variant("deck", "D: Deck auf J1, Zelle 653040 obendrauf", "653040", (-3.0, -3.5)),
    Variant("deck_803040", "D mit Zelle 803040", "803040", (-3.0, -3.5)),
]


def box(x0, x1, y0, y1, z0, z1):
    return cq.Workplane("XY").box(x1 - x0, y1 - y0, z1 - z0, centered=False).translate((x0, y0, z0))


def cell_box(v: Variant):
    t, w, length, _ = CELLS[v.cell]
    x0, y0 = v.battery_xy
    if v.name == "platte":
        return (x0, x0 + w, y0, y0 + length)      # unter der Platte: Länge entlang y
    return (x0, x0 + length, y0, y0 + w)          # Deck: 40 mm über die Höhe, 30 mm quer


def db_outline(v: Variant):
    """Platte: Umriss der Hauptplatine. Deck: ragt oben und unten 3 mm über, weil die Zelle
    40 mm hoch ist (Hauptplatine 34 mm). Beide ohne Kupfer in der Antennen-Sperrzone."""
    if v.name == "platte":
        outline = box(0, 34, -4, 43.8, DB_Z0, DB_Z0 + PCB_T)
    else:
        outline = box(-3.0, 37.0, -4, 43.8, DB_Z0, DB_Z0 + PCB_T)
    return outline.cut(box(*KEEPOUT))


def db_parts(v: Variant) -> dict:
    """Bauteile der Zusatzplatine (Hüllquader), alle auf der Unterseite im Raum über J1.
    BOOT braucht kein Teil: Nadelloch in der Unterkante direkt auf den BOOT-Taster des Boards."""
    z0, z1 = DB_Z0, DB_Z0 + PCB_T
    sw = (z0 - 2.0, z0)   # E-Switch TL6340, seitlich, 3,85 x 2,9 x 2,0
    header = (26.35, 33.45, 10.5, 26.24, z0 - HEADER_T, z0)
    if v.name == "platte":
        return {
            "stiftleiste": header,
            # Oberkante (x = 34): HOCH, RUNTER links von J1, REC und LED rechts davon
            "taster_hoch": (30.45, 34.3, 1.0, 3.9, *sw),
            "taster_runter": (30.45, 34.3, 6.0, 8.9, *sw),
            "taster_rec": (30.45, 34.3, 27.0, 29.9, *sw),
            "led": (32.8, 34.0, 30.6, 32.2, z0 - 0.6, z0),
            # Linke Seite oben: Ein/Aus-Schieber Alps SSSS811101 (6,7 x 2,6 x 1,4)
            "schieber": (26.5, 33.2, -4.3, -1.7, z0 - 1.4, z0),
            # Unterkante rechts: Ladekontakte (Platzhalter magnetischer 2-Pol-Verbinder)
            "ladekontakte": (-0.3, 4.0, 33.0, 43.0, z0 - 4.0, z0),
            # LRA Ø 8 x 3,2 und DRV2605L neben der Zelle
            "motor": (6.0, 14.0, 32.0, 40.0, z0 - 3.2, z0),
            "haptiktreiber": (15.0, 18.0, 33.0, 36.0, z0 - 1.0, z0),
        }
    return {
        "stiftleiste": header,
        # Oberkante (x = 37): HOCH, RUNTER links von J1, REC und LED rechts davon
        "taster_hoch": (33.4, 37.3, 1.0, 3.9, *sw),
        "taster_runter": (33.4, 37.3, 6.0, 8.9, *sw),
        "taster_rec": (33.4, 37.3, 27.0, 29.9, *sw),
        "led": (35.9, 37.1, 30.6, 32.2, z0 - 0.6, z0),
        # Linke Seite oben: Ein/Aus-Schieber
        "schieber": (26.5, 33.2, -4.3, -1.7, z0 - 1.4, z0),
        # Unterkante (x = -3): Ladekontakte mittig
        "ladekontakte": (-3.3, 1.0, 14.0, 26.0, z0 - 4.0, z0),
        # Oben rechts neben der Zelle: LRA, Haptik-Treiber
        "motor": (5.0, 13.0, 32.0, 40.0, z1, z1 + 3.2),
        "haptiktreiber": (15.0, 18.0, 29.0, 32.0, z0 - 1.0, z0),
    }


def build(v: Variant):
    solids = {k: box(*b) for k, b in BOARD.items()}
    solids["lautsprecher"] = box(*SPEAKER)
    solids["zusatzplatine"] = db_outline(v)
    for k, b in db_parts(v).items():
        solids[k] = box(*b)
    x0, x1, y0, y1 = cell_box(v)
    if v.name == "platte":
        # Zelle liegt auf Isolierfolie über den Bauteilen der Hauptplatine
        under = [b for k, b in BOARD.items() if k not in ("platine", "display")
                 and b[0] < x1 and b[1] > x0 and b[2] < y1 and b[3] > y0]
        bz0 = max(b[5] for b in under) + GAP
    else:
        bz0 = DB_Z0 + PCB_T + GAP
    solids["akku"] = box(x0, x1, y0, y1, bz0, bz0 + CELLS[v.cell][0])
    return solids


def overlap(a, b):
    try:
        return a.intersect(b).val().Volume()
    except Exception:
        return 0.0


def check(v: Variant, solids: dict):
    # Randbauteile sitzen im Hüllquader teilweise in der Platine (USB-C mittig eingelassen,
    # Taster am Rand unter Platinenniveau); USB-C/Display ist ein Artefakt der Hüllquader
    allowed = {frozenset(p) for p in (("platine", "usb_c"), ("display", "usb_c"),
                                      ("platine", "taster_boot"), ("platine", "taster_pwr"))}
    problems = []
    names = sorted(solids)
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            if frozenset((a, b)) in allowed:
                continue
            vol = overlap(solids[a], solids[b])
            if vol > 0.01:
                problems.append(f"Kollision {a} / {b}: {vol:.2f} mm³")
    ko = box(*KEEPOUT)
    for k in ("akku", "motor", "ladekontakte", "taster_rec", "led", "haptiktreiber"):
        if k in solids and overlap(solids[k], ko) > 0.01:
            problems.append(f"{k} liegt in der Antennen-Sperrzone")
    return problems


def envelope(solids: dict):
    bbs = [s.val().BoundingBox() for s in solids.values()]
    xmin, xmax = min(b.xmin for b in bbs), max(b.xmax for b in bbs)
    ymin, ymax = min(b.ymin for b in bbs), max(b.ymax for b in bbs)
    zmax = max(b.zmax for b in bbs)
    zf = BOARD["display"][4] - FRONT_GAP - WALL_FRONT
    return {
        "x": (xmin - GAP - WALL_SIDE, xmax + GAP + WALL_SIDE),
        "y": (ymin - GAP - WALL_SIDE, ymax + GAP + WALL_SIDE),
        "z": (zf, zmax + GAP + WALL_BACK),
    }


def report(v: Variant, solids: dict):
    e = envelope(solids)
    t, w, length, mah = CELLS[v.cell]
    bb = solids["akku"].val().BoundingBox()
    return {
        "aussen_mm (quer x hoch x dick)": f"{e['y'][1] - e['y'][0]:.1f} x {e['x'][1] - e['x'][0]:.1f} x "
                                          f"{e['z'][1] - e['z'][0]:.1f}",
        "zelle": f"{v.cell}, {t:g} x {w:g} x {length:g} mm, {mah} mAh",
        "zelle_z": f"{bb.zmin:.2f}..{bb.zmax:.2f}",
    }


def export(v: Variant, solids: dict, out="out"):
    import os
    os.makedirs(out, exist_ok=True)
    asm = cq.Assembly(name=f"rev_j_{v.name}")
    for k, s in solids.items():
        asm.add(s, name=k)
    asm.save(f"{out}/bauraum_{v.name}.step")
    if v.name in ("platte", "deck"):
        draw(v, solids, f"../bilder/bauraum_{v.name}.png")


# Farben je Gruppe: Hauptplatine grau, Zusatzplatine grün, Bedienteile blau, Akku rot
STYLE = {"zusatzplatine": ("#3a7d44", 0.25), "akku": ("#c0392b", 0.30)}
CONTROLS = ("taster_hoch", "taster_runter", "taster_rec", "schieber", "led", "taster_boot",
            "ladekontakte", "motor", "haptiktreiber")
LABELS = {"taster_hoch": "HOCH", "taster_runter": "RUNTER", "taster_rec": "REC", "schieber": "Ein/Aus",
          "led": "LED", "motor": "Motor", "ladekontakte": "Ladekontakte", "taster_boot": "BOOT", "taster_pwr": "PWR",
          "haptiktreiber": "DRV", "stiftleiste": "J1", "akku": "Akku", "antenne": "Antenne", "usb_c": "USB-C",
          "microsd": "microSD", "j6_akku": "J6", "j2_lautsprecher": "J2", "lautsprecher": "Lautsprecher"}


def draw(v: Variant, solids: dict, path: str):
    """Vorderansicht im Querformat (durchsichtig, alle Ebenen) und Schnitt von unten."""
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.patches import Rectangle

    e = envelope(solids)
    fig, (ax1, ax2) = plt.subplots(2, 1, figsize=(8, 10), gridspec_kw={"height_ratios": [46, 26]})
    for name, s in solids.items():
        bb = s.val().BoundingBox()
        color, alpha = STYLE.get(name, ("#2c6fbb", 0.55) if name in CONTROLS else ("#777777", 0.12))
        if name in ("platine", "display"):
            color, alpha = "#999999", 0.06
        # Vorderansicht: L_x = y + 4, L_y = x
        ax1.add_patch(Rectangle((bb.ymin + 4, bb.xmin), bb.ylen, bb.xlen, fc=color, alpha=alpha, ec=color, lw=0.8))
        # Schnitt (Blick von unten): L_x = y + 4, z nach oben = nach hinten
        ax2.add_patch(Rectangle((bb.ymin + 4, bb.zmin), bb.ylen, bb.zlen, fc=color, alpha=alpha, ec=color, lw=0.8))
        if name in LABELS:
            ax1.text(bb.ymin + 4 + bb.ylen / 2, bb.xmin + bb.xlen / 2, LABELS[name], ha="center", va="center",
                     fontsize=7)
    k = KEEPOUT
    ax1.add_patch(Rectangle((k[2] + 4, k[0]), k[3] - k[2], k[1] - k[0], fill=False, ls="--", ec="#c0392b", lw=0.8))
    ax1.text(k[2] + 4.5, k[1] - 0.5, "Sperrzone Antenne", fontsize=6, color="#c0392b", va="top")
    (x0, x1), (y0, y1), (zf, zb) = e["x"], e["y"], e["z"]
    ax1.add_patch(Rectangle((y0 + 4, x0), y1 - y0, x1 - x0, fill=False, ec="k", lw=1.2))
    ax2.add_patch(Rectangle((y0 + 4, zf), y1 - y0, zb - zf, fill=False, ec="k", lw=1.2))
    for ax in (ax1, ax2):
        ax.set_aspect("equal")
        ax.grid(True, lw=0.2)
        ax.set_xlim(y0 + 2, y1 + 6)
    ax1.set_ylim(x0 - 2, x1 + 2)
    ax2.set_ylim(zf - 2, zb + 2)
    ax1.set_title(f"{v.title}: Vorderansicht quer, durchsichtig (mm)", fontsize=9)
    ax2.set_title(f"Schnitt von unten, vorn = unten; Dicke {zb - zf:.1f} mm", fontsize=9)
    ax2.set_ylabel("Tiefe z (mm)")
    fig.tight_layout()
    fig.savefig(path, dpi=110)
    plt.close(fig)


if __name__ == "__main__":
    ok = True
    for v in VARIANTS:
        s = build(v)
        probs = check(v, s)
        print(f"\n== {v.title}")
        for k, val in report(v, s).items():
            print(f"   {k}: {val}")
        for p in probs:
            print("   !", p)
        ok &= not probs
        if "--export" in sys.argv:
            export(v, s)
    sys.exit(0 if ok else 1)
