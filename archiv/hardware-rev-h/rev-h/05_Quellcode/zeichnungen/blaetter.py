"""Cerebro Rev H: Zeichnungssatz. Erzeugt SVG/PDF je Blatt in out_z/."""
import os, sys, math, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import hlr
from zeich import Sheet, View, num, W_WIDE, W_NARROW
from teile import G, g_of, proj, section, shape

OUT = "out_z"
os.makedirs(OUT, exist_ok=True)
SHEETS = []

STD_TOL = "ISO 2768-c · Tolerierung ISO 8015"
PA12 = "PA12, SLS-gesintert"
OBERFL_SLS = "gestrahlt, schwarz gefärbt · Kanten ISO 13715"


def save(sh, fname):
    p = os.path.join(OUT, fname)
    open(p + ".svg", "w").write(sh.svg())
    subprocess.run(["rsvg-convert", "-f", "pdf", "-o", p + ".pdf", p + ".svg"], check=True)
    SHEETS.append(p)
    return p


def tag(sh, x, y, s):
    """Formelement-Kennzeichen (Kreis mit Buchstabe)."""
    sh.circle(x, y, 2.6, w=0.25, fill="#fff")
    sh.text(x, y + 1.25, s, h=2.5, anchor="middle")


def tag_at(v, p3, s, dx, dy):
    x, y = v.P(p3)
    v.sh.line(x, y, x + dx, y + dy, w=0.18)
    v.sh.circle(x, y, 0.4, fill="#000", w=0)
    L = math.hypot(dx, dy)
    tag(v.sh, x + dx + dx / L * 2.6, y + dy + dy / L * 2.6, s)


def table(sh, x, y, cols, rows, title=None, h=2.2, rh=4.6, head_h=5.5):
    """cols: [(Titel, Breite, Ausrichtung)]"""
    W = sum(c[1] for c in cols)
    if title:
        sh.text(x, y - 1.8, title, h=3.5, bold=True)
    sh.rect(x, y, W, head_h, sw=0.5, fill="#fff")
    xx = x
    for (t, w, al) in cols:
        sh.text(xx + 1.0, y + head_h - 1.6, t, h=2.0, bold=True)
        xx += w
    yy = y + head_h
    for r in rows:
        nl = max(len(c) if isinstance(c, list) else 1 for c in r)
        H = rh + (nl - 1) * (h + 1.2)
        xx = x
        for (cdef, val) in zip(cols, r):
            w, al = cdef[1], cdef[2]
            vals = val if isinstance(val, list) else [val]
            for i, vline in enumerate(vals):
                ty = yy + rh - 1.3 + i * (h + 1.2)
                if al == "r":
                    sh.text(xx + w - 1.0, ty, vline, h=h, anchor="end")
                elif al == "c":
                    sh.text(xx + w / 2, ty, vline, h=h, anchor="middle")
                else:
                    sh.text(xx + 1.0, ty, vline, h=h)
            xx += w
        sh.line(x, yy + H, x + W, yy + H, w=0.18)
        yy += H
    sh.rect(x, y, W, yy - y, sw=0.5)
    xx = x
    for (t, w, al) in cols[:-1]:
        xx += w
        sh.line(xx, y, xx, yy, w=0.25)
    return yy


def xyz(p):
    return f"{num(p[0])} / {num(p[1])} / {num(p[2])}"


# =====================================================================
# CRB-H-0100 Frontschale
# =====================================================================
FS_META = dict(titel="Frontschale", untertitel="Gehäuseoberteil, Gerät Cerebro",
               werkstoff=PA12, masse="ca. 6,2 g", massstab="2:1", toleranz=STD_TOL, oberflaeche=OBERFL_SLS)


def frontschale_1():
    sh = Sheet("A3"); sh.frame()
    m = dict(FS_META, sachnr="CRB-H-0100", blatt="1/2")
    sh.title_block(m)
    s = 2.0
    pV, pL, pR, pO, pU = (proj("frontschale", k) for k in ("V", "L", "R", "O", "U"))
    V = View(sh, pV, "V", s, 152, 136.2).draw()
    mid = lambda p: (p["bb"][0] + p["bb"][1]) / 2
    midv = lambda p: (p["bb"][2] + p["bb"][3]) / 2
    L = View(sh, pL, "L", s, 244, 136.2, center_uv=(mid(pL), V.cv)).draw()
    R = View(sh, pR, "R", s, 66, 136.2, center_uv=(mid(pR), V.cv)).draw()
    U = View(sh, pU, "U", s, 152, 47, center_uv=(V.cu, midv(pU))).draw()
    O = View(sh, pO, "O", s, 152, 227, center_uv=(V.cu, midv(pO))).draw()

    # --- Mittellinien
    V.center_cross(G(-5.0, 8.2, 0), 4.4); V.center_cross(G(30.2, 48.7, 0), 1.8)
    for y in (21.6, 32.1):
        L.center_cross(G(0, y, 9.3), 3.0)
    R.center_cross(G(40, 45.4, 7.7), 1.8)
    R.axis(G(40, 22.6, 9.75), G(40, 34.8, 9.75), ext=0)
    R.axis(G(40, 12.2, 6.2), G(40, 12.2, 9.7), ext=0)
    for t_ in (5.1, 7.5):
        U.center_cross(G(10.4, 0, t_), 1.5)
    for x in (10.83, 28.61):
        U.center_cross(G(x, 0, 10.4), 2.7)
    U.axis(G(19.72, 0, 2.3), G(19.72, 0, 10.3), ext=0)
    O.center_cross(G(32.1, 54.2, 7.7), 1.8)
    O.axis(G(19.7, 54.2, 2.9), G(19.7, 54.2, 10.2), ext=0)

    # --- Vorderansicht
    V.cut_line(G(19.7, 54.2, 0), G(19.7, 0, 0), "A", (1, 0))
    V.cut_line(G(0, 28.7, 0), G(40, 28.7, 0), "B", (0, 1))
    V.dim(G(0, 0, 0), G(40, 0, 0), "h", lvl=1, shift=-10)
    V.dim(G(-9.0, 8.2, 0), G(40, 0, 0), "h", lvl=2)
    V.dim(G(40, 0, 0), G(40, 54.2, 0), "v", lvl=1, shift=20)
    V.dim(G(-5.0, 8.2, 0), G(0, 0, 0), "v", lvl=-1)
    V.dim(G(-5.0, 8.2, 0), G(0, 8.2, 0), "h", off=-12, side=-1)
    V.dim(G(5.8, 24.0, 0), G(33.6, 24.0, 0), "h", off=0, tol="±0,1", shift=8)
    V.dim(G(29.0, 15.0, 0), G(29.0, 42.8, 0), "v", off=0, tol="±0,1", shift=7)
    V.dim(G(0, 35.0, 0), G(5.8, 35.0, 0), "h", off=0)
    V.dim(G(12.0, 0, 0), G(12.0, 15.0, 0), "v", off=0)
    V.leader(G(-5.0, 8.2 + 2.2, 0), -2, -18, "Ø4,4")
    V.leader(G(-5.0 - 4.0 * 0.707, 8.2 + 4.0 * 0.707, 0), -4, -7, "R4")
    V.leader(G(40 - 1.23, 1.23, 0), 8, 9, "4× R4,2")
    V.leader(G(18.2 + 6.0, 48.9 + 1.5, 0), 9, -15, "27× Ø0,9 – 0,5 tief", ["Raster 1,5 × 1,5"], dot=True)
    tag_at(V, G(18.2 + 6.0, 48.9 - 1.5, 0), "P", 8, 10)
    tag_at(V, G(30.2, 48.7, 0), "N", 6, 4)
    tag_at(V, G(33.6, 15.0, 0), "B", -6, 6)
    # --- Seitenansicht von links (rechts platziert)
    L.dim(G(0, 0, 0), G(0, 0, 13.0), "h", lvl=2)
    L.dim(G(0, 1.5, 0), G(0, 1.5, 4.7), "h", lvl=1, side=1)
    L.dim(G(0, 1.5, 4.7), G(0, 1.5, 7.9), "h", lvl=1, side=-1)
    L.dim(G(0, 54.2, 0), G(0, 54.2, 9.3), "h", lvl=-1)
    L.dim(G(0, 0, 9.3), G(0, 21.6, 9.3), "v", lvl=1)
    L.dim(G(0, 0, 9.3), G(0, 32.1, 9.3), "v", lvl=2)
    L.leader(G(0, 32.1 + 1.06, 9.3 - 1.06), 10, -12, "2× Ø3 +0,1/0")
    tag_at(L, G(0, 21.6, 9.3), "D", 7, 8)
    # --- Seitenansicht von rechts (links platziert)
    R.dim(G(40, 0, 7.95), G(40, 12.2, 7.95), "v", lvl=-1)
    R.dim(G(40, 0, 9.75), G(40, 28.7, 9.75), "v", lvl=-2)
    R.dim(G(40, 0, 7.7), G(40, 45.4, 7.7), "v", lvl=-3, shift=12)
    R.dim(G(40, 54.2, 0), G(40, 54.2, 9.75), "h", lvl=-2)
    R.dim(G(40, 54.2, 0), G(40, 54.2, 7.7), "h", lvl=-1)
    tag_at(R, G(40, 28.7 + 3.5, 9.75), "E", 6, -4)
    tag_at(R, G(40, 12.2 + 1.0, 7.95), "F", 5, -6)
    tag_at(R, G(40, 45.4, 7.7), "M", 5, -5)
    # --- Ansicht von unten (oben platziert)
    U.dim(G(0, 0, 0), G(19.72, 0, 0), "h", lvl=-1, shift=4)
    U.dim(G(0, 0, 0), G(10.83, 0, 0), "h", lvl=-2, side=-1)
    U.dim(G(10.83, 0, 0), G(28.61, 0, 0), "h", lvl=-2, tol="±0,05")
    U.dim(G(40, 0, 0), G(40, 0, 10.4), "v", lvl=1)
    tag_at(U, G(19.72 + 4.9, 0, 6.28 - 1.0), "G", 7, -6)
    tag_at(U, G(10.4, 0, 5.1), "H", -6, -6)
    tag_at(U, G(28.61, 0, 10.4), "J", 7, 3)
    # --- Draufsicht (unten platziert)
    tag_at(O, G(19.7 - 5.3, 54.2, 6.55 + 3.0), "K", -10, 4)
    tag_at(O, G(32.1, 54.2, 7.7), "L", 8, 4)
    O.dim(G(0, 54.2, 0), G(0, 54.2, 13.0), "v", lvl=-1)

    # --- Hinweise
    x0 = 288
    y = sh.notes(x0, 24, [
        "1  Nicht bemaßte Geometrie (Rippen, Halter, Kabel-",
        "   kämme, Bosse) nach 3D-Modell",
        "   CRB-H-0100_Frontschale.step; Modell maßgebend.",
        "2  Formelemente A bis Q mit Lage und Größe:",
        "   Tabelle auf Blatt 2. Bezug x: linke, y: untere",
        "   Außenfläche, t: Frontfläche.",
        "3  Außenkanten verrundet: Frontkante R0,8,",
        "   Teilungsfuge R0,4.",
        "4  D, J und N nach dem Druck mit Reibahle bzw.",
        "   Bohrer auf Maß bringen, gratfrei.",
        "5  Frontfläche ist Sichtfläche: keine Stützstruktur,",
        "   keine Kennzeichnung. Teilenummer innen.",
        "6  Maße in mm. Ungeklammerte Maße gelten für das",
        "   fertige, gefärbte Teil.",
    ], h=2.5)
    sh.text(x0, y + 4, "Rückansicht, Schnitte A–A und B–B: Blatt 2", h=2.5, italic=True)
    pI = proj("frontschale", "ISO")
    View(sh, pI, "ISO", 1.0, 354, 182).draw(w=0.35)
    sh.text(354, 214, "Isometrie 1:1, unbemaßt", h=2.5, anchor="middle")
    return save(sh, "CRB-H-0100_Frontschale_Blatt1")


FS_FEATURES = [
    ("A", "4", ["Kernloch Ø1,7, 3,2 tief, im Boss Ø4,4", "für M2 (gewindeformend)"], ["5,7 / 4,4 / 5,3", "33,7 / 4,4 / 5,3", "5,7 / 48,4 / 5,3", "33,7 / 48,4 / 5,3"], "t = Bossstirn"),
    ("B", "1", ["Sichtfenster 27,8 × 27,8 ±0,1, durch", "Fase außen 0,9 × 45°"], ["19,7 / 28,9 / –"], "Mitte"),
    ("C", "1", ["Tasche Fensterscheibe 30,4 × 30,4 +0,1/0", "0,6 tief, von innen"], ["19,7 / 28,9 / 1,0…1,6"], "Mitte"),
    ("D", "2", ["Bohrung Ø3 +0,1/0, durch, Achse x", "Stößel Taste HOCH / RUNTER"], ["– / 32,1 / 9,3", "– / 21,6 / 9,3"], "links"),
    ("E", "1", ["Langloch 10,4 × 3,4, durch, Achse x", "Taste REC"], ["– / 28,7 / 9,75"], "rechts"),
    ("F", "1", ["Schlitz 8,0 (y) × 3,0 (t), durch", "Ein/Aus-Schieber"], ["– / 12,2 / 7,95"], "rechts"),
    ("G", "1", ["Durchbruch 9,8 × 4,0, R1,6, durch", "Senkung außen 12,5 × 7,0, R2,5, 1,2 tief"], ["19,72 / – / 6,28"], "unten, USB-C"),
    ("H", "2", ["Bohrung Ø1,5, durch, Achse y", "Senkung innen Ø4,0 × 0,5 (ePTFE)"], ["10,4 / – / 5,1", "10,4 / – / 7,5"], "unten, Mikrofon"),
    ("J", "2", ["Einpressbohrung Ø1,42 +0,05/0, 3,0 lang", "Senkung außen Ø2,7 × 0,4"], ["10,83 / – / 10,4", "28,61 / – / 10,4"], "unten, Ladekontakt"),
    ("K", "38", ["Bohrung Ø1,0, durch, Raster 1,5 versetzt", "Reihen 8-7-8-7-8; Tasche innen 13,0 × 7,4 × 0,6"], ["19,7 / – / 6,55"], "oben, Mitte Feld"),
    ("L", "1", ["Bohrung Ø1,8, durch, Achse y", "Tasche innen Ø4,0 × 0,5"], ["32,1 / – / 7,7"], "oben"),
    ("M", "1", ["Bohrung Ø1,8, durch, Achse x", "Tasche innen Ø4,0 × 0,5"], ["– / 45,4 / 7,7"], "rechts"),
    ("N", "1", ["Bohrung Ø1,8, durch, Achse t", "Lichtleiter Ø1,7"], ["30,2 / 48,7 / –"], "Front"),
    ("P", "27", ["Sackloch Ø0,9, 0,5 tief, Raster 1,5 × 1,5", "Zierraster 9 × 3"], ["18,2 / 48,9 / 0"], "Front, Mitte Feld"),
    ("Q", "1", ["Ösenbohrung Ø4,4, Achse t, Lasche R4", "Laschendicke 3,2"], ["−5,0 / 8,2 / 4,7…7,9"], "Öse links"),
]


def frontschale_2():
    sh = Sheet("A3"); sh.frame()
    m = dict(FS_META, sachnr="CRB-H-0100", blatt="2/2")
    sh.title_block(m)
    s = 2.0
    pH = proj("frontschale", "H")
    H = View(sh, pH, "H", s, 95, 90).draw()
    sA = section("frontschale", "X", 17.0, "+", "L")
    A = View(sh, sA, "L", s, 190, 90, center_uv=((sA["bb"][0] + sA["bb"][1]) / 2, H.cv))
    A.hatch(sA["sec"]); A.draw()
    sB = section("frontschale", "Y", 26.0, "-", "O")
    B = View(sh, sB, "O", s, 95, 212)
    B.hatch(sB["sec"]); B.draw()
    H.label("Rückansicht (Innenseite)", dy=17, h=3.5)
    A.label("A–A", dy=17)
    B.label("B–B", dy=30)
    # Rueckansicht
    for (x, y) in ((5.7, 4.4), (33.7, 4.4), (5.7, 48.4), (33.7, 48.4)):
        H.center_cross(G(x, y, 5.3), 4.4)
    H.dim(G(40, 0, 13), G(0, 0, 13), "h", lvl=1)
    H.dim(G(40, 0, 13), G(40, 54.2, 13), "v", lvl=-2)
    H.dim(G(33.7, 48.4, 5.3), G(5.7, 48.4, 5.3), "h", lvl=-1, tol="±0,05")
    H.dim(G(33.7, 4.4, 5.3), G(33.7, 48.4, 5.3), "v", lvl=-1, tol="±0,05")
    H.dim(G(4.55, 28.9, 1.6), G(34.95, 28.9, 1.6), "h", off=0, tol="+0,1/0", shift=-6)
    H.dim(G(28.0, 13.7, 1.6), G(28.0, 44.1, 1.6), "v", off=0, tol="+0,1/0", shift=8)
    H.leader(G(5.7 + 0.6, 4.4 + 0.6, 5.3), -10, -9, "4× Ø1,7 – 3,2 tief")
    tag_at(H, G(33.7, 4.4, 5.3), "A", -8, -8)
    tag_at(H, G(9.0, 40.0, 1.6), "C", 8, 8)
    # Schnitt A-A (Blick von links, Front rechts)
    A.dim(G(19.7, 0, 0), G(19.7, 0, 13.0), "h", lvl=1)
    A.dim(G(19.7, 54.2, 0), G(19.7, 54.2, 1.6), "h", lvl=-1, side=1)
    A.dim(G(19.7, 52.7, 13.0), G(19.7, 54.2, 13.0), "v", lvl=-1, side=-1)
    A.dim(G(19.7, 0, 11.0), G(19.7, 2.4, 11.0), "v", lvl=-1, side=-1)
    zc = A.P(G(19.7, 43.4, 0.9)); A.sh.circle(zc[0], zc[1], 2.6 * 2.0, w=0.25); A.sh.text(zc[0] + 4.5, zc[1] - 4.5, "Z", h=5.0)
    A.dim(G(19.7, 54.2, 11.8), G(19.7, 54.2, 13.0), "h", lvl=-1, side=-1)
    # Schnitt B-B (Blick von oben, Front unten)
    B.dim(G(0, 28.7, 0), G(2.4, 28.7, 0), "h", lvl=-1, side=-1)
    B.dim(G(37.6, 28.7, 0), G(40, 28.7, 0), "h", lvl=-1, side=1)
    B.dim(G(2.4, 28.7, 0), G(37.6, 28.7, 0), "h", lvl=-2)
    B.dim(G(0, 28.7, 0), G(0, 28.7, 1.6), "v", lvl=-1, side=1)
    # Einzelheit Z 10:1
    Zs = 10.0
    zc0 = G(19.7, 43.4, 0.9)
    Zv = View(sh, sA, "L", Zs, 180, 224, center_uv=hlr.to2d("L", zc0))
    Zv.clip_begin(180, 224, 26.0); Zv.hatch(sA["sec"], sp=2.0, key="z"); Zv.draw(); Zv.clip_end()
    sh.circle(180, 224, 26.0, w=0.25)
    sh.text(180, 192, "Z (10:1)", h=5.0, anchor="middle")
    Zv.dim(G(19.7, 45.6, 0), G(19.7, 45.6, 1.6), "h", off=0)
    Zv.dim(G(19.7, 43.9, 1.0), G(19.7, 43.9, 1.6), "h", off=0, side=-1)
    Zv.dim(G(19.7, 42.8, 1.6), G(19.7, 44.1, 1.6), "v", off=-9)
    Zv.leader(G(19.7, 42.8 + 0.45, 0.45), 12, 16, "0,9 × 45°")
    sh.text(150, 258, "Fenstertasche C: 30,4 × 30,4 +0,1/0, 0,6 tief", h=2.5)
    sh.text(150, 262.5, "Scheibe 30,2 × 30,2 × 0,5 (CRB-H-0130)", h=2.5)

    # Formelement-Tabelle
    cols = [("Kz.", 8, "c"), ("Anz.", 9, "c"), ("Formelement", 66, "l"), ("Lage x / y / t", 40, "l"), ("Bem.", 30, "l")]
    rows = [[f[0], f[1], f[2], f[3], f[4]] for f in FS_FEATURES]
    y = table(sh, 245, 20, cols, rows, title=None, h=2.0, rh=4.2)
    sh.text(245, 17, "Formelemente (Bezug: x linke, y untere Außenfläche, t Frontfläche)", h=2.5, bold=True)
    sh.notes(245, y + 7, [
        "Schnittflächen schraffiert nach ISO 128-50.",
        "Innenmaß 35,2 × 49,4; Wand 2,4; Frontwand 1,6.",
        "Stufe an der Teilungsfuge: Wand 1,5, Höhe 1,2;",
        "sie nimmt die Zunge des Rückdeckels CRB-H-0110 auf.",
    ], h=2.3, title=None)
    return save(sh, "CRB-H-0100_Frontschale_Blatt2")


RD_META = dict(titel="Rückdeckel", untertitel="Gehäuseunterteil, Gerät Cerebro", werkstoff=PA12, masse="ca. 5,2 g",
               massstab="2:1", toleranz=STD_TOL, oberflaeche=OBERFL_SLS)
RD_FEATURES = [
    ("A", "4", ["Bohrung Ø2,4 durch Dom Ø3,8", "Senkung außen Ø5,0 × 1,2 (O-Ring 2 × 1,2)"], ["5,7 / 4,4", "33,7 / 4,4", "5,7 / 48,4", "33,7 / 48,4"]),
    ("B", "4", ["Magnettasche Ø3,15, 2,8 tief, Achse y", "von innen, Restwand 0,6; Boss Ø4,6"], ["10,8 / – / 15,0", "14,0 / – / 15,0", "25,4 / – / 15,0", "28,6 / – / 15,0"]),
    ("C", "1", ["Vertiefung Antennenfeld 6,0 × 6,0", "0,4 tief, R0,8, außen"], ["7,2 / 46,2 / 17,0"]),
    ("D", "1", ["Dichtnut 1,0 × 0,8, umlaufend", "Stirnfläche, 0,5 bis 1,5 von außen"], ["– / – / 13,0"]),
    ("E", "1", ["Ring Motor Ø9,6 / Ø8,4", "0,8 hoch"], ["7,5 / 24,9 / 15,4"]),
    ("F", "4", ["Eckwinkel Akku 0,8 × 3,0", "1,5 hoch, Feld 21,3 × 34,6"], ["12,1…33,4 /", "9,9…44,5"]),
    ("G", "1", ["Rahmen Treiber innen 5,0 × 3,8", "Wand 0,7, 2,0 hoch, Kerben 1,0"], ["16,2 / 6,4 / 15,4"]),
    ("H", "1", ["Rahmen Diode innen 3,0 × 1,6", "Wand 0,6, 1,1 hoch"], ["23,2 / 7,5 / 15,4"]),
]


def rueckdeckel():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(dict(RD_META, sachnr="CRB-H-0110", blatt="1/1"))
    s = 2.0
    pV, pL, pH = (proj("rueckdeckel", k) for k in ("V", "L", "H"))
    mid = lambda p: (p["bb"][0] + p["bb"][1]) / 2
    V = View(sh, pV, "V", s, 72, 92).draw()
    L = View(sh, pL, "L", s, 140, 92, center_uv=(mid(pL), V.cv)).draw()
    H = View(sh, pH, "H", s, 214, 92, center_uv=(mid(pH), V.cv)).draw()
    sD = section("rueckdeckel", "X", 8.1, "+", "L")
    D = View(sh, sD, "L", s, 290, 92, center_uv=(mid(sD), V.cv)); D.hatch(sD["sec"]); D.draw()
    sC = section("rueckdeckel", "Y", 1.7, "-", "O")
    C = View(sh, sC, "O", s, 72, 196, center_uv=(V.cu, (sC["bb"][2] + sC["bb"][3]) / 2)); C.hatch(sC["sec"]); C.draw()
    V.label("Vorderansicht (Innenseite)", dy=17, h=3.5)
    H.label("Rückansicht (Außenseite)", dy=17, h=3.5)
    D.label("D–D", dy=17)
    sh.text(72, C.box()[1] - 17, "C–C", h=5.0, anchor="middle")
    # Mittellinien
    for (x, y) in ((5.7, 4.4), (33.7, 4.4), (5.7, 48.4), (33.7, 48.4)):
        V.center_cross(G(x, y, 6.5), 3.8); H.center_cross(G(x, y, 17.4), 5.0)
    V.center_cross(G(7.5, 24.9, 15.4), 9.6)
    for x in (10.8, 14.0, 25.4, 28.6):
        C.axis(G(x, 0.4, 15.0), G(x, 3.9, 15.0), ext=1.0)
    for x in (5.7, 33.7):
        C.axis(G(x, 4.4, 6.0), G(x, 4.4, 17.9), ext=0)
    D.axis(G(10.8, 0.4, 15.0), G(10.8, 3.9, 15.0), ext=1.0)
    # Schnittverlaeufe
    V.cut_line(G(10.8, 54.2, 0), G(10.8, 0, 0), "D", (1, 0))
    V.cut_line(G(0, 4.4, 0), G(40, 4.4, 0), "C", (0, 1))
    # Vorderansicht
    V.dim(G(0, 0, 13), G(40, 0, 13), "h", lvl=1, shift=8)
    V.dim(G(0, 0, 13), G(0, 54.2, 13), "v", lvl=-2)
    V.dim(G(5.7, 48.4, 6.5), G(33.7, 48.4, 6.5), "h", lvl=-1, tol="±0,05")
    V.dim(G(5.7, 4.4, 6.5), G(5.7, 48.4, 6.5), "v", lvl=-1, tol="±0,05")
    tag_at(V, G(33.7, 48.4, 6.5), "A", -7, 6)
    tag_at(V, G(25.4, 3.0, 15.0), "B", 4, -9)
    tag_at(V, G(7.5 + 3.4, 24.9 + 3.4, 15.4), "E", 6, -6)
    tag_at(V, G(12.1, 44.5, 15.4), "F", 6, 5)
    tag_at(V, G(16.2, 9.0, 15.4), "G", 2, -9)
    tag_at(V, G(23.2, 8.3, 15.4), "H", 4, -8)
    tag_at(V, G(1.0, 30.0, 13.0), "D", 6, 0)
    # Seitenansicht
    L.dim(G(0, 0, 6.5), G(0, 0, 17.4), "h", lvl=2)
    L.dim(G(0, 0, 13.0), G(0, 0, 17.4), "h", lvl=1)
    L.dim(G(0, 54.2, 11.8), G(0, 54.2, 13.0), "h", lvl=-1, side=-1)
    L.leader(G(0, 54.2 - 0.4, 17.3), -6, -8, "R0,8")
    # Rueckansicht
    H.dim(G(40, 0, 17.4), G(0, 0, 17.4), "h", lvl=1)
    H.dim(G(10.2, 49.2, 17.4), G(4.2, 49.2, 17.4), "h", lvl=-1)
    H.dim(G(4.2, 43.2, 17.4), G(4.2, 49.2, 17.4), "v", lvl=1, shift=0)
    H.leader(G(33.7 - 1.77, 48.4 + 1.77, 17.4), 6, -10, "4× Ø5 – 1,2 tief")
    tag_at(H, G(7.2, 46.2, 17.4), "C", -7, 9)
    # Schnitt D-D (Magnettasche, Motorring)
    D.dim(G(10.8, 0, 6.5), G(10.8, 0, 17.4), "h", lvl=1)
    D.dim(G(10.8, 54.2, 15.4), G(10.8, 54.2, 17.4), "h", lvl=-1, side=1)
    D.dim(G(10.8, 0.0, 16.6), G(10.8, 0.6, 16.6), "v", lvl=1, side=-1)
    D.dim(G(10.8, 0.6, 16.6), G(10.8, 3.4, 16.6), "v", lvl=2, side=1)
    # Schnitt C-C (Schraubdom, Senkung, Nut)
    C.dim(G(5.7 - 2.5, 4.4, 17.4), G(5.7 + 2.5, 4.4, 17.4), "h", lvl=-1, text="Ø5")
    C.dim(G(33.7 - 1.9, 4.4, 6.5), G(33.7 + 1.9, 4.4, 6.5), "h", lvl=1, text="Ø3,8")
    C.dim(G(5.7 - 1.2, 4.4, 6.5), G(5.7 + 1.2, 4.4, 6.5), "h", lvl=1, text="Ø2,4", side=-1)
    C.dim(G(0, 4.4, 16.2), G(0, 4.4, 17.4), "v", lvl=-1, side=1)
    C.dim(G(0, 4.4, 6.5), G(0, 4.4, 17.4), "v", lvl=-2)
    zc = C.P(G(1.0, 4.4, 13.4)); sh.circle(zc[0], zc[1], 4.0, w=0.25); sh.text(zc[0] - 7, zc[1] - 3, "Y", h=5.0)
    # Einzelheit Y 10:1 (Nut, Zunge)
    Yc = (60, 252)
    Yv = View(sh, sC, "O", 10.0, Yc[0], Yc[1], center_uv=hlr.to2d("O", G(1.0, 4.4, 13.0)))
    Yv.clip_begin(Yc[0], Yc[1], 24.0); Yv.hatch(sC["sec"], sp=2.0, key="y"); Yv.draw(); Yv.clip_end()
    sh.circle(Yc[0], Yc[1], 24.0, w=0.25)
    sh.text(Yc[0], Yc[1] - 27, "Y (10:1)", h=5.0, anchor="middle")
    Yv.dim(G(0.5, 4.4, 13.0), G(1.5, 4.4, 13.0), "h", off=-14)
    Yv.dim(G(0, 4.4, 13.0), G(0.5, 4.4, 13.0), "h", off=-14, side=-1)
    Yv.dim(G(1.5, 4.4, 13.0), G(1.5, 4.4, 13.8), "v", off=12, side=1)
    Yv.dim(G(1.65, 4.4, 11.8), G(2.4, 4.4, 11.8), "h", off=8, side=-1)
    Yv.dim(G(2.4, 4.4, 11.8), G(2.4, 4.4, 13.0), "v", off=8)
    # Tabelle + Hinweise
    cols = [("Kz.", 7, "c"), ("Anz.", 8, "c"), ("Formelement", 60, "l"), ("Lage x / y / t", 28, "l")]
    rows = [[f[0], f[1], f[2], f[3]] for f in RD_FEATURES]
    sh.text(125, 171, "Formelemente (Bezug wie CRB-H-0100)", h=2.5, bold=True)
    table(sh, 125, 174, cols, rows, h=2.0, rh=4.0)
    sh.notes(242, 175, [
        "1  Nicht bemaßte Geometrie nach 3D-Modell",
        "   CRB-H-0110_Rueckdeckel.step; Modell maßgebend.",
        "2  Bezug x: linke, y: untere Außenfläche,",
        "   t: Frontfläche der Frontschale (CRB-H-0100).",
        "3  Kanten: Rückseite R0,8, Teilungsfuge R0,4.",
        "4  Magnete N30H Ø3 × 2 mit 2K-Epoxid einkleben,",
        "   Polung nach Montageanleitung (CRB-H-0000).",
        "5  Dichtnut D: Silikonschnur Ø1,0, ca. 170 mm.",
    ], h=2.4, title="Hinweise")
    return save(sh, "CRB-H-0110_Rueckdeckel")


# =====================================================================
# Kleinteile (A4)
# =====================================================================
import cadquery as cq


def rot_shape(name, ang):
    sh_ = shape(name)
    return sh_.rotate(cq.Vector(0, 0, 0), cq.Vector(0, 1, 0), ang) if ang else sh_


def kleinteil(name, ang, meta, scale, dims, notes, fname, iso_scale=None, centers=None, gap=26.0, views=("V", "L", "O"), x0=0.0):
    sh = Sheet("A4"); sh.frame()
    sh.title_block(meta)
    shp = rot_shape(name, ang)
    key = f"{name}_r{ang}"
    P = {v: proj(key, v, shp=shp) for v in views + ("ISO",)}
    bb = P["V"]["bb"]
    wV, hV = (bb[1] - bb[0]) * scale, (bb[3] - bb[2]) * scale
    bL = P["L"]["bb"]; wL = (bL[1] - bL[0]) * scale
    bO = P["O"]["bb"]; hO = (bO[3] - bO[2]) * scale
    cx = 30 + 18 + wV / 2 + x0
    cy = 22 + 14 + hV / 2
    V = View(sh, P["V"], "V", scale, cx, cy).draw()
    L = View(sh, P["L"], "L", scale, cx + wV / 2 + gap + wL / 2, cy, center_uv=((bL[0] + bL[1]) / 2, V.cv)).draw()
    O = View(sh, P["O"], "O", scale, cx, cy + hV / 2 + gap + hO / 2, center_uv=(V.cu, (bO[2] + bO[3]) / 2)).draw()
    vs = {"V": V, "L": L, "O": O}
    if centers:
        centers(vs)
    dims(vs)
    isc = iso_scale or scale
    bI = P["ISO"]["bb"]
    I = View(sh, P["ISO"], "ISO", isc, 250, 52).draw(w=0.35)
    sh.text(250, 52 + (bI[3] - bI[2]) * isc / 2 + 7, f"Isometrie {num(isc)}:1", h=2.5, anchor="middle")
    sh.notes(178, 96, notes, h=2.3, title="Hinweise")
    return save(sh, fname)


def km(titel, unter, sachnr, werkstoff, masse, mst, ober=OBERFL_SLS):
    return dict(titel=titel, untertitel=unter, sachnr=sachnr, werkstoff=werkstoff, masse=masse, massstab=mst,
                toleranz="ISO 2768-f · Tolerierung ISO 8015", oberflaeche=ober, blatt="1/1")


def taste_nav(up=True):
    y0 = 29.4 if up else 18.9
    name = "taste_hoch" if up else "taste_runter"
    s = 1 if up else -1

    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        V.dim((-10.4, y0 - 4.5, 4.6), (-3.4, y0 - 4.5, 4.6), "h", lvl=1)
        V.dim((-3.4, y0 - 4.5, 4.6), (-3.4, y0 + 4.5, 4.6), "v", lvl=1)
        V.leader((-3.4 - 0.59, y0 + 4.5 - 0.59, 4.6), 6, -8, "4× R2")
        yb, yt = y0 - 1.2 * s, y0 + 1.6 * s
        V.dim((-6.9 + 1.6, min(yb, yt), 4.6), (-6.9 + 1.6, max(yb, yt), 4.6), "v", off=0, side=1)
        V.dim((-10.4, y0 - 4.5, 4.6), (-6.9 + 1.6, min(yb, yt), 4.6), "v", lvl=-1)
        V.leader((-6.9, yt - 0.3 * s, 4.6), -16, -16 if up else 16, "Pfeil 2,8 × 3,2", ["0,4 tief graviert"], dot=True)
        L.dim((0, y0 - 4.5, 3.0), (0, y0 - 4.5, 4.6), "h", lvl=1, side=1)
        L.dim((0, y0 - 4.5, 0.15), (0, y0 - 4.5, 4.6), "h", lvl=2)
        L.dim((0, y0 - 1.3, 1.0), (0, y0 + 1.3, 1.0), "v", lvl=-1, text="Ø2,6", tol="-0,05/-0,1")
        L.leader((0, y0 + 4.5 - 0.15, 4.5), 6, -8, "R0,5")
        O.dim((-10.4, 0, 0.15), (-7.5, 0, 0.15), "h", lvl=1)
    def centers(v):
        v["L"].axis((0, y0, 0.0), (0, y0, 4.6), ext=1.5)
        v["O"].axis((-7.5, y0, 0.0), (-7.5, y0, 4.6), ext=1.5)
        v["V"].axis((-6.9, y0 - 4.5, 4.6), (-6.9, y0 + 4.5, 4.6), ext=1.5)
    nr = "CRB-H-0120" if up else "CRB-H-0121"
    titel = "Taste HOCH" if up else "Taste RUNTER"
    notes = [
        f"1  Pfeil zeigt {'nach oben (+y)' if up else 'nach unten (−y)'} im Einbau.",
        "2  Stößel Ø2,6 läuft in Bohrung Ø3 (CRB-H-0100, D)",
        "   mit O-Ring 1,8 × 0,6 als Dichtung.",
        "3  Stößelachse 0,6 unter Kopfmitte (Achse D 7,5,",
        "   Kopfmitte D 6,9).",
        "4  Stößelstirn eben, gratfrei: drückt direkt auf",
        "   den Betätiger TL6340AF160Q.",
        "5  Nicht bemaßte Geometrie nach 3D-Modell.",
    ]
    return kleinteil(name, 90, km(titel, "Bedienteil links, Gerät Cerebro", nr, PA12 + ", orange", "ca. 0,1 g", "5:1"),
                     5.0, dims, notes, f"{nr}_{titel.replace(' ', '_')}", iso_scale=4.0, centers=centers, x0=22.0)


def taste_rec():
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        V.dim((3.4, 19.0, 39.2), (10.4, 19.0, 39.2), "h", lvl=1)
        V.dim((10.4, 19.0, 39.2), (10.4, 33.0, 39.2), "v", lvl=1)
        V.dim((3.4, 20.1, 39.2), (3.4, 20.7, 39.2), "v", lvl=-1, side=-1)
        V.dim((3.4, 20.4, 39.2), (3.4, 31.6, 39.2), "v", lvl=-2, text="8 × 1,4 (= 11,2)")
        V.leader((6.9, 33.0, 39.2), 8, -8, "R3,5")
        L.dim((0, 19.0, 37.6), (0, 19.0, 39.2), "h", lvl=1, side=1)
        L.dim((0, 19.0, 34.9), (0, 19.0, 39.2), "h", lvl=2)
        L.dim((0, 21.0, 36.0), (0, 31.0, 36.0), "v", lvl=-1)
        L.dim((0, 33.0, 38.85), (0, 33.0, 39.2), "h", lvl=-1, side=-1)
        O.dim((6.45, 0, 34.9), (9.45, 0, 34.9), "h", lvl=1)
        O.dim((3.4, 0, 34.9), (7.95, 0, 34.9), "h", lvl=2, shift=-5)
    def centers(v):
        v["V"].axis((6.9, 19.0, 39.2), (6.9, 33.0, 39.2), ext=1.5)
        v["V"].axis((3.4, 26.0, 39.2), (10.4, 26.0, 39.2), ext=1.5)
        v["O"].axis((7.95, 26, 34.9), (7.95, 26, 39.2), ext=1.5)
    notes = [
        "1  9 Rillen 0,6 breit, 0,35 tief, quer über den Kopf.",
        "2  Kopf Stadion 14 × 7, Stößel Stadion 10 × 3,0.",
        "3  Stößelachse 1,05 hinter Kopfmitte",
        "   (Achse D 7,95, Kopfmitte D 6,9).",
        "4  Stößel läuft im Langloch 10,4 × 3,4",
        "   (CRB-H-0100, E); Stirn eben, gratfrei.",
        "5  Nicht bemaßte Geometrie nach 3D-Modell (STEP).",
    ]
    return kleinteil("taste_rec", -90, km("Taste REC", "Bedienteil rechts, Gerät Cerebro", "CRB-H-0122", PA12 + ", orange", "ca. 0,2 g", "5:1"),
                     5.0, dims, notes, "CRB-H-0122_Taste_REC", iso_scale=3.0, centers=centers)


def schieber():
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        V.dim((3.4, 9.0, 38.9), (8.9, 9.0, 38.9), "h", lvl=1)
        V.dim((8.9, 9.0, 38.9), (8.9, 14.0, 38.9), "v", lvl=1)
        V.dim((3.4, 10.1, 38.9), (3.4, 12.9, 38.9), "v", lvl=-1, text="2 × 1,4")
        V.leader((8.9 - 0.29, 14.0 - 0.29, 38.9), 6, -7, "4× R1")
        L.dim((0, 9.0, 37.5), (0, 9.0, 38.9), "h", lvl=1, side=1)
        L.dim((0, 9.0, 34.5), (0, 9.0, 38.9), "h", lvl=2)
        L.dim((0, 10.2, 35.5), (0, 12.8, 35.5), "v", lvl=-1)
        O.dim((4.95, 0, 34.5), (7.35, 0, 34.5), "h", lvl=1)
    def centers(v):
        v["V"].axis((6.15, 9.0, 38.9), (6.15, 14.0, 38.9), ext=1.5)
        v["V"].axis((3.4, 11.5, 38.9), (8.9, 11.5, 38.9), ext=1.5)
    notes = [
        "1  3 Rillen 0,5 breit, 0,35 tief.",
        "2  Kopf 5,0 × 5,5, Steg 2,6 × 2,4 (mittig).",
        "3  Steg läuft im Schlitz 8 × 3 (CRB-H-0100, F)",
        "   mit TPU-Manschette; Stellung EIN drückt PWR.",
        "4  Nicht bemaßte Geometrie nach 3D-Modell.",
    ]
    return kleinteil("schieber", -90, km("Schieber", "Ein/Aus-Schieber, Gerät Cerebro", "CRB-H-0123", PA12 + ", orange", "ca. 0,05 g", "5:1"),
                     5.0, dims, notes, "CRB-H-0123_Schieber", iso_scale=4.0, centers=centers)


def lichtleiter():
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        L.dim((0, 46.0, -2.2), (0, 46.0, 1.8), "h", lvl=1, tol="±0,1")
        L.dim((0, 45.15, 0), (0, 46.85, 0), "v", lvl=-1, text="Ø1,7", tol="0/-0,05")
    def centers(v):
        v["V"].center_cross((27.5, 46.0, 1.8), 1.7)
        v["L"].axis((0, 46.0, -2.2), (0, 46.0, 1.8), ext=1.5)
        v["O"].axis((27.5, 0, -2.2), (27.5, 0, 1.8), ext=1.5)
    notes = [
        "1  Werkstoff klar; Stirnflächen poliert,",
        "   rechtwinklig, Kanten gebrochen ≤ 0,1.",
        "2  Einbau in Bohrung Ø1,8 (CRB-H-0100, N),",
        "   bündig zur Front, mit UV-Kleber.",
        "3  Alternative: PMMA-Rundstab Ø1,75 ablängen",
        "   (Bohrung dann auf Ø1,85 aufreiben).",
    ]
    return kleinteil("lichtleiter", 0, km("Lichtleiter", "LED-Anzeige, Gerät Cerebro", "CRB-H-0124", "PMMA klar oder Klarharz (SLA)", "ca. 0,01 g", "10:1",
                     ober="poliert"), 10.0, dims, notes, "CRB-H-0124_Lichtleiter", iso_scale=8.0, centers=centers)


def bock_links():
    y0 = 29.4
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        V.dim((0.2, y0 - 2.1, -4.51), (3.6, y0 - 2.1, -4.51), "h", lvl=1)
        V.dim((3.6, y0 - 2.1, -4.51), (3.6, y0 + 2.1, -4.51), "v", lvl=1)
        O.dim((0.2, y0 + 2.1, -4.51), (1.73, y0 + 2.1, -4.51), "h", lvl=1, text="1,53")
        O.dim((1.73, y0 + 2.1, -4.51), (3.6, y0 + 2.1, -4.51), "h", lvl=1, side=1, text="1,87")
        O.dim((0.2, y0, -6.5), (0.2, y0, -4.51), "v", lvl=-1, text="2")
        O.dim((3.6, y0, -5.9), (3.6, y0, -4.51), "v", lvl=1, text="1,4")
    notes = [
        "1  2 Stück je Gerät (Taste HOCH und RUNTER).",
        "2  Falz 1,87 × 1,4 zeigt zur Platine und liegt",
        "   über der Padspalte x 2,83 (Lötstellen, Litzen).",
        "3  Mit 2K-Epoxid auf die Platinenrückseite",
        "   kleben; Taster TL6340 auf die Oberseite.",
        "4  Mindestwandstärke SLS beachten (≥ 0,6).",
    ]
    return kleinteil("bock_hoch", 0, km("Tasterbock links", "Träger Seitentaster HOCH/RUNTER", "CRB-H-0125", PA12, "ca. 0,02 g", "10:1"),
                     10.0, dims, notes, "CRB-H-0125_Tasterbock_links", iso_scale=8.0, gap=20.0)


def bock_rechts():
    y0 = 26.0
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        V.dim((31.9, y0 - 2.1, -6.36), (34.3, y0 - 2.1, -6.36), "h", lvl=1)
        V.dim((34.3, y0 - 2.1, -6.36), (34.3, y0 + 2.1, -6.36), "v", lvl=1)
        O.dim((31.9, y0, -6.95), (31.9, y0, -6.36), "v", lvl=-1, tol="±0,05")
    notes = [
        "1  Distanzplatte für den REC-Taster auf dem",
        "   TF-Halter der Platine; 1 Stück je Gerät.",
        "2  Dicke 0,59 liegt an der SLS-Grenze. Alternativ",
        "   aus 0,6-mm-PET- oder FR4-Platte schneiden.",
        "3  Beidseitig mit 2K-Epoxid kleben.",
    ]
    return kleinteil("bock_rec", 0, km("Tasterbock rechts", "Distanzplatte Taster REC", "CRB-H-0126", PA12 + " (alt. PET/FR4 0,6)", "< 0,01 g", "10:1"),
                     10.0, dims, notes, "CRB-H-0126_Tasterbock_rechts", iso_scale=8.0, gap=20.0)


# =====================================================================
# Ladestation
# =====================================================================
def M(a, h, e):
    """Ladeschale: a ab linker Seitenflaeche, h ab Standflaeche, e ab Vorderkante -> Tisch-Modell."""
    return (a - 8.9, h - 20.0, 3.61 - e)


LS_FEATURES = [
    ("A", "2", ["Bohrung Ø1,6, durch Platte 3,0", "Achse ⟂ Anschlagfläche (45°), Federkontakt"], ["17,03 / 12,0 / 7,8", "34,81 / 12,0 / 7,8"]),
    ("B", "4", ["Magnettasche Ø3,15, 2,4 tief, von innen", "Restwand 0,6 zur Anschlagfläche"], ["17,0 · 20,2 · 31,6 · 34,8", "/ 8,8 / 11,0"]),
    ("C", "1", ["Tasche Federkontakt-Platine", "24,2 × 5,2 × 3,6 (Vorderwand 1,1)"], ["13,8…38,0 / – / –"]),
    ("D", "1", ["Vertiefung Filz 30,6 × 33,0 × 0,8", "in der Rampe"], ["10,9…41,5 / – / –"]),
    ("E", "1", ["Zierrille 40,4 × 0,6 × 0,5", "Vorderschräge"], ["6,0…46,4 / – / –"]),
    ("F", "1", ["Ausschnitt USB-C 9,4 × 3,6, R1,5", "Rückwand, durch"], ["26,2 / 5,6 / –"]),
    ("G", "4", ["Dom Ø6,0 mit Kernloch Ø1,7, 5,5 tief", "für Senkschraube M2 × 8 (Deckel)"], ["4,0 / 2,0 / 4,0", "48,4 / 2,0 / 4,0", "4,0 / 2,0 / 38,9", "48,4 / 2,0 / 38,9"]),
    ("H", "1", ["Prägeschrift CEREBRO, 3,4 hoch, 0,5 tief", "Vorderschräge, mittig"], ["26,2 / – / –"]),
]


def ladeschale():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(dict(titel="Ladeschale", untertitel="Grundkörper Ladestation Cerebro", sachnr="CRB-H-0210", werkstoff=PA12,
                        masse="ca. 11,2 g", massstab="2:1", toleranz=STD_TOL, oberflaeche=OBERFL_SLS, blatt="1/1"))
    s = 2.0
    nm = "ladeschale_tab"
    pV, pO = proj(nm, "V"), proj(nm, "O")
    mid = lambda p: (p["bb"][0] + p["bb"][1]) / 2
    V = View(sh, pV, "V", s, 92, 72).draw()
    sA = section(nm, "X", 8.13, "+", "L")
    A = View(sh, sA, "L", s, 228, 72, center_uv=(mid(sA), V.cv)); A.hatch(sA["sec"]); A.draw()
    O = View(sh, pO, "O", s, 92, 190, center_uv=(V.cu, (pO["bb"][2] + pO["bb"][3]) / 2)).draw()
    A.label("A–A", dy=14)
    V.cut_line(M(17.03, 34.42, 0), M(17.03, 0, 0), "A", (1, 0))
    # Vorderansicht
    V.dim(M(0, 0, 0), M(52.4, 0, 0), "h", lvl=1, shift=12)
    V.dim(M(4.0, 34.42, 0), M(48.4, 34.42, 0), "h", lvl=-1, shift=-12)
    V.dim(M(52.4, 0, 0), M(52.4, 34.42, 0), "v", lvl=1)
    tag_at(V, M(26.2, 3.8, 0), "H", 14, 6)
    tag_at(V, M(40.0, 7.3, 0), "E", 10, -6)
    # Schnitt A-A (Profil)
    A.dim(M(17.03, 0, 42.93), M(17.03, 0, 0), "h", lvl=1)
    A.dim(M(17.03, 0, 0), M(17.03, 16.6, 0), "v", lvl=1)
    tag_at(A, M(17.03, 12.0, 7.8), "A", 12, -10)
    tag_at(A, M(17.03, 5.0, 10.0), "C", 14, 3)
    tag_at(A, M(17.03, 2.0, 4.0), "G", -16, -3)
    # 45-Grad-Angabe
    p0 = A.P(M(17.03, 34.42, 42.93)); p1 = A.P(M(17.03, 16.6, 25.1))
    sh.text((p0[0] + p1[0]) / 2 + 3, (p0[1] + p1[1]) / 2 - 3, "45°", h=3.5)
    # Draufsicht
    O.dim(M(0, 0, 0), M(0, 0, 42.93), "v", lvl=-1)
    sh.notes(30, 247, [
        "1  Bezug a: linke Seitenfläche, h: Standfläche, e: Vorderkante.",
        "2  Nicht bemaßte Geometrie nach 3D-Modell CRB-H-0210_Ladeschale.step.",
        "3  Druckorientierung nach Dock_Druck.stl (stehend).",
        "4  Kanten: |x-Kanten R2, Stirn R0,7, Backen R1,2 / R0,5.",
        "5  Lage der oberen Gerätekante: Gerät steht auf der Anschlagfläche,",
        "   Rückseite liegt auf der Rampe (Filz D).",
    ], h=2.4, title="Hinweise")
    cols = [("Kz.", 7, "c"), ("Anz.", 8, "c"), ("Formelement", 64, "l"), ("Lage a / h / e", 36, "l")]
    sh.text(292, 25, "Formelemente", h=2.5, bold=True)
    table(sh, 292, 28, cols, [[f[0], f[1], f[2], f[3]] for f in LS_FEATURES], h=2.0, rh=4.0)
    I = View(sh, proj(nm, "ISO"), "ISO", 1.0, 350, 172).draw(w=0.35)
    sh.text(350, 200, "Isometrie 1:1", h=2.5, anchor="middle")
    return save(sh, "CRB-H-0210_Ladeschale")


def dock_deckel():
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        bb = V.p["bb"]
        V.dim((bb[0], bb[2], -18), (bb[1], bb[2], -18), "h", lvl=2)
        V.dim((bb[1], bb[2], -18), (bb[1], bb[3], -18), "v", lvl=2)
        V.dim((-4.9, 0.394, -18), (39.5, 0.394, -18), "h", lvl=1, tol="±0,1")
        V.dim((-4.9, 0.394, -18), (-4.9, 35.315, -18), "v", lvl=-1, tol="±0,1")
        L.dim((0, 20, -20.0), (0, 20, -18.0), "h", lvl=1, side=-1)
    def centers(v):
        for (x, y) in ((-4.9, 0.394), (39.5, 0.394), (-4.9, 35.315), (39.5, 35.315)):
            v["V"].center_cross((x, y, -18), 2.2)
    notes = [
        "1  Innenseite (Schienen) zeigt nach oben in die",
        "   Ladeschale; Füße außen.",
        "2  4× Senkung Ø4,0 / Ø2,2, 1,0 tief, für",
        "   Senkschraube M2 × 8 in Dom G (CRB-H-0210).",
        "3  4× Vertiefung Ø8,0 × 0,9 außen für",
        "   Silikonfüße 3M SJ5376.",
        "4  Schienen und Anschläge halten den",
        "   USB-C-Breakout (Adafruit 4090).",
        "5  Dicke 2,0; Kanten R1,0 / R0,5.",
        "6  Nicht bemaßte Geometrie nach 3D-Modell.",
    ]
    return kleinteil("dock_deckel_tab", 0, km("Dock-Deckel", "Bodendeckel Ladestation", "CRB-H-0211", PA12, "ca. 3,5 g", "2:1"),
                     2.0, dims, notes, "CRB-H-0211_Dock-Deckel", iso_scale=1.0, centers=centers, gap=22.0, x0=-6)


def scheibe():
    import os as _o
    if not _o.path.exists("brep/scheibe.step"):
        w = cq.Workplane("XY").box(30.2, 30.2, 0.5).edges("|Z").chamfer(0.5)
        cq.exporters.export(w, "brep/scheibe.step")
    def dims(v):
        V, L, O = v["V"], v["L"], v["O"]
        V.dim((-15.1, -15.1, 0.25), (15.1, -15.1, 0.25), "h", lvl=1, tol="±0,05")
        V.dim((15.1, -15.1, 0.25), (15.1, 15.1, 0.25), "v", lvl=1, tol="±0,05")
        V.leader((15.1 - 0.25, 15.1 - 0.25, 0.25), 8, -8, "4× 0,5 × 45°")
        L.dim((0, -15.1, -0.25), (0, -15.1, 0.25), "h", lvl=1, side=1, tol="±0,05")
    def centers(v):
        v["V"].axis((-15.1, 0, 0.25), (15.1, 0, 0.25)); v["V"].axis((0, -15.1, 0.25), (0, 15.1, 0.25))
    notes = [
        "1  Werkstoff PC oder PMMA, glasklar, beidseitig",
        "   mit Schutzfolie bis zur Montage.",
        "2  Zuschnitt (Laser oder Ritzen), Kanten",
        "   gratfrei; keine Kratzer im Sichtbereich 27,8².",
        "3  Einbau in Tasche C der Frontschale",
        "   (CRB-H-0100), von innen mit UV-Kleber",
        "   am Rand verkleben.",
    ]
    return kleinteil("scheibe", 0, km("Fensterscheibe", "Sichtfenster Display", "CRB-H-0130", "PC oder PMMA, klar, 0,5 mm", "ca. 0,5 g", "2:1",
                     ober="glänzend, Schutzfolie"), 2.0, dims, notes, "CRB-H-0130_Fensterscheibe", iso_scale=1.0, centers=centers, gap=18.0)


# =====================================================================
# Baugruppen
# =====================================================================
def assemble(parts, key):
    """parts: [(stepname, (dx,dy,dz))] -> Compound."""
    sol = []
    for (n, off) in parts:
        sh_ = shape(n)
        if off != (0, 0, 0):
            sh_ = sh_.translate(cq.Vector(*off))
        sol.append(sh_)
    return cq.Compound.makeCompound(sol)


DEV_ALL = ["frontschale", "rueckdeckel", "taste_hoch", "taste_runter", "taste_rec", "schieber", "lichtleiter", "bock_hoch",
           "bock_runter", "bock_rec", "k_scheibe", "k_board2", "k_taster_hoch", "k_taster_runter", "k_taster_rec", "k_motor",
           "k_treiber", "k_akku", "k_band", "k_led", "k_diode", "k_schrauben", "k_zielkontakte", "k_magnete"]

# Explosion (Geraetesystem): Verschiebung je Teil
EXPL = {
    "frontschale": (0, 0, 0), "k_zielkontakte": (0, -16, 0), "lichtleiter": (0, 0, 14),
    "taste_hoch": (-16, 0, 0), "taste_runter": (-16, 0, 0), "taste_rec": (16, 0, 0), "schieber": (16, 0, 0),
    "k_scheibe": (0, 0, -16), "k_board2": (0, 0, -34), "k_led": (0, 0, -34),
    "bock_hoch": (-6, 0, -34), "bock_runter": (-6, 0, -34), "k_taster_hoch": (-6, 0, -34), "k_taster_runter": (-6, 0, -34),
    "bock_rec": (6, 0, -34), "k_taster_rec": (6, 0, -34),
    "k_akku": (0, 0, -54), "k_band": (0, 0, -50),
    "k_motor": (0, 0, -68), "k_treiber": (0, 0, -68), "k_diode": (0, 0, -68),
    "rueckdeckel": (0, 0, -84), "k_magnete": (0, -12, -84), "k_schrauben": (0, 0, -112),
}

DEV_POS = [  # Pos, Menge, Einheit, Benennung, Sachnummer/Norm, Werkstoff/Hersteller, Bemerkung, Teil fuer Hinweislinie, Punkt
    (1, "1", "Stk", "Frontschale", "CRB-H-0100", "PA12 SLS", "", "frontschale", (35.0, 51.5, -5.0)),
    (2, "1", "Stk", "Rückdeckel", "CRB-H-0110", "PA12 SLS", "", "rueckdeckel", (36.5, 40.0, -15.6)),
    (3, "1", "Stk", "Taste HOCH", "CRB-H-0120", "PA12 SLS, orange", "", "taste_hoch", (-4.6, 31.0, -6.9)),
    (4, "1", "Stk", "Taste RUNTER", "CRB-H-0121", "PA12 SLS, orange", "", "taste_runter", (-4.6, 17.0, -6.9)),
    (5, "1", "Stk", "Taste REC", "CRB-H-0122", "PA12 SLS, orange", "", "taste_rec", (39.2, 30.0, -6.9)),
    (6, "1", "Stk", "Schieber", "CRB-H-0123", "PA12 SLS, orange", "", "schieber", (38.9, 12.0, -6.15)),
    (7, "1", "Stk", "Lichtleiter", "CRB-H-0124", "PMMA klar", "UV-Kleber", "lichtleiter", (27.5, 46.0, 1.8)),
    (8, "2", "Stk", "Tasterbock links", "CRB-H-0125", "PA12 SLS", "2K-Epoxid", "bock_hoch", (1.0, 29.4, -6.5)),
    (9, "1", "Stk", "Tasterbock rechts", "CRB-H-0126", "PA12 SLS / PET 0,6", "2K-Epoxid", "bock_rec", (33.0, 26.0, -6.95)),
    (10, "1", "Stk", "Fensterscheibe 30,2 × 30,2 × 0,5", "CRB-H-0130", "PC/PMMA klar", "UV-Kleber", "k_scheibe", (5.0, 35.0, 0.2)),
    (11, "1", "Stk", "ESP32-S3-ePaper-1.54G mit Akku", "Waveshare", "Waveshare", "Akku = Pos. 12", "k_board2", (34.0, 40.0, -4.5)),
    (12, "1", "Stk", "LiPo-Akku (Lieferumfang Pos. 11)", "–", "Waveshare", "", "k_akku", (30.4, 30.0, -10.0)),
    (13, "3", "Stk", "Seitentaster TL6340AF160Q", "141-TL6340AF160QCT-ND", "E-Switch", "", "k_taster_rec", (33.5, 27.5, -7.5)),
    (14, "1", "Stk", "Vibrationsmotor VC0825B002F", "1670-VC0825B002F-ND", "Vybronics", "Ø8 ERM", "k_motor", (1.0, 22.2, -13.6)),
    (15, "1", "Stk", "MOSFET AO3400A, SOT-23", "785-1000-1-ND", "Alpha & Omega", "Treiberpaket", "k_treiber", (16.0, 3.5, -12.0)),
    (16, "1", "Stk", "Diode 1N4148W, SOD-123", "1N4148W-FDICT-ND", "Diodes Inc.", "im Treiberpaket", None, None),
    (17, "2", "Stk", "Widerstand 100 Ω, 0603", "311-100HRCT-ND", "Yageo", "Gate, LED", None, None),
    (18, "1", "Stk", "Widerstand 4,7 kΩ, 0603", "541-2201-1-ND", "Vishay", "Gate-Pulldown", None, None),
    (19, "1", "Stk", "Kondensator 100 nF, 0603", "1276-1000-1-ND", "Samsung", "am Motor", None, None),
    (20, "1", "Stk", "LED weiß 0603 LTW-C191TS5", "160-1724-1-ND", "Lite-On", "hinter Pos. 7", "k_led", (27.5, 46.0, -2.5)),
    (21, "1", "Stk", "Schottky-Diode B5819W, SOD-123", "B5819W-TPMSCT-ND", "MCC", "Ladepfad", "k_diode", (22.0, 5.0, -13.0)),
    (22, "2", "Stk", "Zielkontakt 3024-0-01-15-00-00-03-0", "ED90524-ND", "Mill-Max", "einpressen", "k_zielkontakte", (25.91, -2.7, -8.6)),
    (23, "4", "Stk", "Magnet NdFeB Ø3 × 2, N30H", "1835-M1219-2-ND", "Comus", "2K-Epoxid", "k_magnete", (22.7, -2.1, -13.2)),
    (24, "4", "Stk", "Linsenschraube ISO 7380-1 M2 × 14", "ISO 7380-1", "A2 (Edelstahl)", "", "k_schrauben", (31.0, 45.7, -15.6)),
    (25, "4", "Stk", "Scheibe ISO 7089 – 2", "ISO 7089", "A2", "unter Pos. 24", None, None),
    (26, "4", "Stk", "O-Ring 2 × 1,2", "–", "NBR 70", "Senkung Ø5", None, None),
    (27, "2", "Stk", "O-Ring 1,8 × 0,6", "–", "NBR 70", "Stößel Pos. 3, 4", None, None),
    (28, "170", "mm", "Silikon-Rundschnur Ø1,0", "–", "Silikon", "Dichtnut", None, None),
    (29, "1", "Stk", "Akustikvlies 13 × 7,4", "–", "PES-Vlies", "Lautsprecher", None, None),
    (30, "4", "Stk", "ePTFE-Membran Ø4, klebend", "–", "ePTFE", "Taschen H, L, M", None, None),
    (31, "1", "Stk", "Klebeband doppels. 21 × 34", "3M160892-ND", "3M 9474LE", "Akku", "k_band", (9.7, 8.0, -13.3)),
    (32, "1", "Stk", "USB-C-Staubstopfen, Silikon", "–", "Silikon", "Senkung G", None, None),
    (33, "nB", "m", "Kynar-Litze AWG30", "K397-ND, K325-ND", "Jonard", "Verdrahtung", None, None),
    (34, "nB", "–", "Schrumpfschlauch, 2K-Epoxid, UV-Kleber", "Q2F16-KIT-ND", "–", "Hilfsstoffe", None, None),
]


def balloon_layout(items, cx, cy, rx, ry, minsep=10.0):
    """items: [(pos, (x,y))] -> Ballonpositionen auf Ellipse um (cx,cy), nach Winkel sortiert und gespreizt."""
    pts = []
    for pos, (x, y) in items:
        a = math.atan2(y - cy, x - cx)
        pts.append([a, pos, (x, y)])
    pts.sort()
    n = len(pts)
    # Winkel spreizen
    step = 2 * math.pi / max(n, 1)
    for it in range(200):
        moved = False
        for i in range(n):
            j = (i + 1) % n
            da = (pts[j][0] - pts[i][0]) % (2 * math.pi)
            need = minsep / ((rx + ry) / 2)
            if da < need:
                pts[i][0] -= (need - da) / 2; pts[j][0] += (need - da) / 2; moved = True
        if not moved:
            break
    return [(pos, p, (cx + rx * math.cos(a), cy + ry * math.sin(a))) for a, pos, p in pts]


def draw_balloons(sh, lay, r=4.0):
    for pos, (px, py), (bx, by) in lay:
        L = math.hypot(bx - px, by - py)
        ux, uy = (bx - px) / L, (by - py) / L
        sh.line(px, py, bx - ux * r, by - uy * r, w=0.25)
        sh.circle(px, py, 0.5, fill="#000", w=0)
        sh.circle(bx, by, r, w=0.35, fill="#fff")
        sh.text(bx, by + 1.75, str(pos), h=3.5, anchor="middle")


def ges_blatt1():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(dict(titel="Gerät Cerebro", untertitel="Zusammenbau, Ansichten", sachnr="CRB-H-0000", werkstoff="–", masse="–",
                        massstab="2:1", toleranz="ISO 2768-c", oberflaeche="–", doku_art="Zusammenbauzeichnung", blatt="1/3",
                        index="B", datum="12.12.2026", aenderung="Pos. 18 Gate-Pulldown 100 kΩ durch 4,7 kΩ ersetzt"))
    asm = assemble([(n, (0, 0, 0)) for n in DEV_ALL], "dev")
    s = 2.0
    P = {v: proj("asm_dev", v, shp=asm) for v in ("V", "L", "O", "ISOB")}
    V = View(sh, P["V"], "V", s, 120, 120).draw()
    mid = lambda p: (p["bb"][0] + p["bb"][1]) / 2
    L = View(sh, P["L"], "L", s, 222, 120, center_uv=(mid(P["L"]), V.cv)).draw()
    O = View(sh, P["O"], "O", s, 120, 222, center_uv=(V.cu, (P["O"]["bb"][2] + P["O"]["bb"][3]) / 2)).draw()
    V.dim(G(0, 0, 0), G(40, 0, 0), "h", lvl=1, shift=8)
    V.dim(G(-9.0, 8.2, 0), G(40, 0, 0), "h", lvl=2)
    V.dim(G(40, 0, 0), G(40, 54.2, 0), "v", lvl=1)
    L.dim(G(0, 0, 0), G(0, 0, 17.4), "h", lvl=2)
    L.dim(G(0, 0, 13.0), G(0, 0, 17.4), "h", lvl=1, side=1)
    O.dim(G(0, 54.2, 0), G(0, 54.2, 17.4), "v", lvl=-1)
    I = View(sh, P["ISOB"], "ISOB", 1.0, 340, 150).draw(w=0.3)
    sh.text(340, 190, "Isometrie von hinten 1:1", h=2.5, anchor="middle")
    sh.notes(290, 24, [
        "1  Stückliste: Blatt 3. Explosionsdarstellung: Blatt 2.",
        "2  Stromlaufplan und Verdrahtung: CRB-H-0001.",
        "3  Montagefolge nach Bauanleitung (docs/bauanleitung).",
        "4  Schrauben Pos. 24 handfest, max. 0,15 N·m;",
        "   Dome pressen die Platine gegen die Bosse.",
        "5  Magnete Pos. 23 gleichpolig zu den Dock-",
        "   Magneten ausrichten (Gerät muss anziehen).",
        "6  Dichtnut vor dem Schließen mit Pos. 28",
        "   belegen; Schnurenden stumpf stoßen.",
        "7  Kontakte Pos. 22 bündig einpressen, innen",
        "   mit 2K-Epoxid (Kragen) sichern.",
    ], h=2.4)
    return save(sh, "CRB-H-0000_Geraet_Blatt1")


def ges_blatt2():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(dict(titel="Gerät Cerebro", untertitel="Explosionsdarstellung", sachnr="CRB-H-0000", werkstoff="–", masse="–",
                        massstab="2:1", toleranz="–", oberflaeche="–", doku_art="Zusammenbauzeichnung", blatt="2/3",
                        index="B", datum="12.12.2026", aenderung="Pos. 18 Gate-Pulldown 100 kΩ durch 4,7 kΩ ersetzt"))
    parts = [(n, EXPL[n]) for n in DEV_ALL]
    asm = assemble(parts, "expl")
    pI = proj("asm_expl", "ISOB", shp=asm)
    s = 2.0
    I = View(sh, pI, "ISOB", s, 178, 136)
    I.draw(w=0.35)
    # Positionsnummern
    items = []
    for row in DEV_POS:
        pos, part, pt = row[0], row[7], row[8]
        if part is None:
            continue
        o = EXPL[part]
        items.append((pos, I.P((pt[0] + o[0], pt[1] + o[1], pt[2] + o[2]))))
    x0, y0, x1, y1 = I.box()
    lay = balloon_layout(items, (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 + 16, (y1 - y0) / 2 + 12, minsep=11)
    draw_balloons(sh, lay)
    sh.text(30, 266, "Explosionsdarstellung, Blick von hinten oben links", h=3.5, bold=True)
    sh.text(30, 272, "Pos. 16 bis 19 im Treiberpaket (Pos. 15), Pos. 25 bis 30, 32 bis 34 nicht dargestellt.", h=2.5)
    return save(sh, "CRB-H-0000_Geraet_Blatt2")


def stueckliste(sh, x, y, rows, title, compact=False):
    cols = [("Pos.", 10, "c"), ("Menge", 12, "r"), ("Einh.", 10, "c"), ("Benennung", 80, "l"), ("Sachnummer / Norm / DigiKey", 62, "l"),
            ("Werkstoff / Hersteller", 42, "l"), ("Bemerkung", 38, "l")]
    if compact:
        cols = [("Pos.", 9, "c"), ("Menge", 11, "r"), ("Einh.", 9, "c"), ("Benennung", 66, "l"), ("Sachnummer / DigiKey", 44, "l"),
                ("Hersteller", 32, "l"), ("Bemerkung", 27, "l")]
    sh.text(x, y - 2, title, h=3.5, bold=True)
    return table(sh, x, y, cols, [[str(r[0]), r[1], r[2], r[3], r[4], r[5], r[6]] for r in rows], h=2.2, rh=4.9)


def ges_blatt3():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(dict(titel="Gerät Cerebro", untertitel="Stückliste nach ISO 7573", sachnr="CRB-H-0000", werkstoff="–", masse="–",
                        massstab="–", toleranz="–", oberflaeche="–", doku_art="Stückliste", blatt="3/3",
                        index="B", datum="12.12.2026", aenderung="Pos. 18 Gate-Pulldown 100 kΩ durch 4,7 kΩ ersetzt"))
    stueckliste(sh, 30, 24, DEV_POS, "Stückliste Gerät (CRB-H-0000)")
    sh.text(30, 210, "nB = nach Bedarf. DigiKey-Nummern Stand 10.12.2026, Pos. 18 Stand 12.12.2026; Kleinteile ohne Nummer im Fachhandel.", h=2.3)
    return save(sh, "CRB-H-0000_Geraet_Blatt3")


DOCK_POS = [
    (1, "1", "Stk", "Ladeschale", "CRB-H-0210", "PA12 SLS", "", "ladeschale", None),
    (2, "1", "Stk", "Dock-Deckel", "CRB-H-0211", "PA12 SLS", "", "dock_deckel", None),
    (3, "2", "Stk", "Federkontakt 0906-2-15-20-75-14-11-0", "ED8182-ND", "Mill-Max", "Hub 1,4", "k_pogo", None),
    (4, "1", "Stk", "Lochrasterplatine, Zuschnitt 23 × 4,6", "1528-3904-ND", "Adafruit 3904", "Raster 2,54", "k_dock_platine", None),
    (5, "1", "Stk", "USB-C-Breakout mit 5,1 kΩ an CC", "1528-2873-ND", "Adafruit 4090", "", "k_usbc", None),
    (6, "1", "Stk", "PTC-Sicherung MF-MSMF050-2, 1812", "MF-MSMF050-2CT-ND", "Bourns", "0,5 A halten", "k_ptc", None),
    (7, "4", "Stk", "Magnet NdFeB Ø3 × 2, N30H", "1835-M1219-2-ND", "Comus", "2K-Epoxid", "k_dock_magnete", None),
    (8, "4", "Stk", "Senkschraube M2 × 8, selbstformend", "für Kunststoff", "A2", "", None, None),
    (9, "4", "Stk", "Silikonfuß Bumpon SJ5376, Ø8", "3M156256-ND", "3M", "Vertiefung Deckel", None, None),
    (10, "1", "Stk", "Filz 0,8, Zuschnitt 30,6 × 33", "–", "Filz, selbstklebend", "Rampe, D", None, None),
    (11, "nB", "m", "Kynar-Litze AWG30", "K397-ND", "Jonard", "", None, None),
]


def dock_bg():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(dict(titel="Ladestation", untertitel="Zusammenbau mit Stückliste", sachnr="CRB-H-0200", werkstoff="–", masse="–",
                        massstab="1:1", toleranz="–", oberflaeche="–", doku_art="Zusammenbauzeichnung", blatt="1/1"))
    names = ["ladeschale", "dock_deckel", "k_pogo", "k_dock_platine", "k_usbc", "k_ptc", "k_dock_magnete"]
    off = {"dock_deckel": (0, -62, 0), "k_usbc": (30, -40, 0), "k_dock_magnete": (0, -14, 0), "k_pogo": (0, -26, 0), "k_dock_platine": (0, -26, 0), "k_ptc": (0, -26, 0)}
    # Tischlage: um X -45 drehen, Deckel nach unten explodieren (Tisch-u = Y)
    sol = []
    for n in names:
        sh_ = shape(n).rotate(cq.Vector(0, 0, 0), cq.Vector(1, 0, 0), -45)
        o = off.get(n, (0, 0, 0))
        sol.append(sh_.translate(cq.Vector(*o)))
    asm = cq.Compound.makeCompound(sol)
    s = 1.0
    P = {v: proj("asm_dock5", v, shp=asm) for v in ("ISOU",)}
    A_ = cq.Compound.makeCompound([shape(n).rotate(cq.Vector(0, 0, 0), cq.Vector(1, 0, 0), -45) for n in names])
    pL = proj("asm_dock_L0", "L", shp=A_)
    V = View(sh, proj("asm_dock_V0", "V", shp=A_), "V", s, 70, 80).draw()
    L = View(sh, pL, "L", s, 140, 80, center_uv=((pL["bb"][0] + pL["bb"][1]) / 2, V.cv)).draw()
    V.dim(M(0, 0, 0), M(52.4, 0, 0), "h", lvl=1)
    V.dim(M(52.4, 0, 0), M(52.4, 34.42, 0), "v", lvl=1)
    L.dim(M(0, 0, 42.93), M(0, 0, 0), "h", lvl=1)
    I = View(sh, P["ISOU"], "ISOU", 1.5, 310, 122).draw(w=0.35)
    sh.text(300, 232, "Explosionsdarstellung, Blick von unten, nicht maßstäblich", h=2.5, anchor="middle")
    def tp(n, p3):
        q = shape(n).rotate(cq.Vector(0, 0, 0), cq.Vector(1, 0, 0), -45).BoundingBox()
        o = off.get(n, (0, 0, 0))
        return I.P(((q.xmin + q.xmax) / 2 + o[0], (q.ymin + q.ymax) / 2 + o[1] + p3, (q.zmin + q.zmax) / 2 + o[2]))
    items = [(1, I.P(M(52.4, 20.0, 20.0))), (2, tp("dock_deckel", 0)), (3, tp("k_pogo", 0)), (4, tp("k_dock_platine", 0)),
             (5, tp("k_usbc", 0)), (6, tp("k_ptc", 0)), (7, tp("k_dock_magnete", 0))]
    x0, y0, x1, y1 = I.box()
    draw_balloons(sh, balloon_layout(items, (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 + 12, (y1 - y0) / 2 + 10, minsep=15))
    stueckliste(sh, 25, 212, DOCK_POS, "Stückliste Ladestation (CRB-H-0200)", compact=True)
    sh.text(30, 30, "Ansichten 1:1", h=3.5, bold=True)
    return save(sh, "CRB-H-0200_Ladestation")


# =====================================================================
# Stromlaufplan
# =====================================================================
import schalt

WIRES = [  # Nr, von, nach, Signal, Farbe, Laenge Modell
    (1, "-A1 J1:1", "-S1:1", "GPIO1", "gelb", 6.6), (2, "-A1 J1:3", "-S2:1", "GPIO2", "gelb", 7.5),
    (3, "-S1:2", "-S2:2", "GND (Brücke)", "schwarz", 12.0), (4, "-A1 J1:6", "-S2:2", "GND", "schwarz", 6.3),
    (5, "-A1 J1:5", "-S3:1", "GPIO3", "orange", 65.2), (6, "-A1 J1:6", "-Q1:S, weiter -S3:2", "GND", "schwarz", 64.8),
    (7, "-A1 J1:12", "-R1", "GPIO44", "blau", 19.2), (8, "-A1 J1:4", "-M1:+", "3V3", "rot", 9.0),
    (9, "-Q1:D", "-M1:−", "Motor −", "grau", 22.6), (10, "-A1 J1:4", "-R3, weiter -P1:A", "3V3", "rot", 52.1),
    (11, "-A1 J1:11", "-P1:K", "GPIO43", "weiß", 65.8), (12, "-X1", "-R5:A", "Laden +", "rot", 9.4),
    (13, "-R5:K", "-A1 VBUS*", "VBUS", "rot", 8.3), (14, "-X2", "-A1 GND (Schirm USB-C)", "GND", "schwarz", 12.4),
    (15, "-A11 VBUS", "-F11", "VBUS (Dock)", "rot", 27.2), (16, "-F11", "-X12", "Laden + (Dock)", "rot", 11.7),
    (17, "-A11 GND", "-X13", "GND (Dock)", "schwarz", 31.4),
]
BMK = [
    ("-A1", "Controller-Board mit Display", "Waveshare ESP32-S3-ePaper-1.54G", "11"),
    ("-G1", "LiPo-Akku 3,7 V", "Lieferumfang -A1", "12"),
    ("-S1 … -S3", "Seitentaster HOCH, RUNTER, REC", "TL6340AF160Q", "13"),
    ("-M1", "Vibrationsmotor ERM Ø8", "VC0825B002F", "14"),
    ("-Q1", "MOSFET N-Kanal", "AO3400A", "15"),
    ("-R4", "Freilaufdiode", "1N4148W", "16"),
    ("-R1, -R3", "Widerstand 100 Ω", "RC0603FR-07100RL", "17"),
    ("-R2", "Widerstand 4,7 kΩ", "RCA06034K70FKEA", "18"),
    ("-C1", "Kondensator 100 nF", "CL10B104KB8NNNC", "19"),
    ("-P1", "LED weiß", "LTW-C191TS5", "20"),
    ("-R5", "Schottky-Diode", "B5819W", "21"),
    ("-X1, -X2", "Zielkontakt (+ / −)", "Mill-Max 3024-0-01-15-00-00-03-0", "22"),
    ("-A11", "USB-C-Breakout, 5,1 kΩ an CC", "Adafruit 4090", "D 5"),
    ("-F11", "PTC-Sicherung 0,5 A", "MF-MSMF050-2", "D 6"),
    ("-X12, -X13", "Federkontakt (+ / −)", "Mill-Max 0906-2-15-20-75-14-11-0", "D 3"),
]


def slp_meta(blatt, unter):
    return dict(titel="Stromlaufplan", untertitel=unter, sachnr="CRB-H-0001", werkstoff="–", masse="–", massstab="–",
                toleranz="–", oberflaeche="–", doku_art="Stromlaufplan", blatt=blatt,
                index="B", datum="12.12.2026", aenderung="-R2 Gate-Pulldown 100 kΩ durch 4,7 kΩ ersetzt")


def slp1():
    return schalt.stromlaufplan(save, slp_meta("1/2", "Gerät und Ladestation, DIN EN 60617"))


def slp2():
    sh = Sheet("A3"); sh.frame()
    sh.title_block(slp_meta("2/2", "Verbindungs- und Betriebsmittelliste"))
    cols = [("Nr.", 9, "c"), ("Von", 32, "l"), ("Nach", 50, "l"), ("Signal", 32, "l"), ("Farbe", 18, "l"), ("Länge", 15, "r"), ("Zuschnitt", 18, "r")]
    rows = []
    for (n, a, b, sig, col, L) in WIRES:
        cut = max(20, int(math.ceil((L + 12) / 5.0) * 5))
        rows.append([str(n), a, b, sig, col, num(L, 1), str(cut)])
    sh.text(30, 24, "Verbindungsliste (Kynar-Litze AWG30, Längen in mm)", h=3.5, bold=True)
    y = table(sh, 30, 28, cols, rows, h=2.2, rh=5.0)
    sh.notes(30, y + 6, [
        "Länge: Leitungsweg im 3D-Modell (Viewer). Zuschnitt: Länge + 12 mm (Abisolieren, Reserve), auf 5 mm gerundet.",
        "Farben nach Montageanleitung; verfügbare Litzenfarben bei Bedarf tauschen, Nr. auf Schrumpfschlauch notieren.",
        "Leitungen Nr. 15 bis 17 liegen in der Ladestation.",
    ], h=2.3, title=None)
    cols2 = [("Kennz.", 22, "l"), ("Benennung", 56, "l"), ("Typ", 58, "l"), ("Pos.", 12, "c")]
    sh.text(232, 24, "Betriebsmittelliste", h=3.5, bold=True)
    table(sh, 232, 28, cols2, [list(r) for r in BMK], h=2.2, rh=5.0)
    sh.text(232, 118, "Pos.: Stückliste CRB-H-0000, D = Stückliste CRB-H-0200.", h=2.3)
    return save(sh, "CRB-H-0001_Stromlaufplan_Blatt2")


INDEX = [
    ("CRB-H-0000", "1/3", "Gerät Cerebro – Zusammenbau, Ansichten", "A3", "2:1"),
    ("CRB-H-0000", "2/3", "Gerät Cerebro – Explosionsdarstellung", "A3", "2:1"),
    ("CRB-H-0000", "3/3", "Gerät Cerebro – Stückliste", "A3", "–"),
    ("CRB-H-0001", "1/2", "Stromlaufplan Gerät und Ladestation", "A3", "–"),
    ("CRB-H-0001", "2/2", "Verbindungs- und Betriebsmittelliste", "A3", "–"),
    ("CRB-H-0100", "1/2", "Frontschale – Ansichten", "A3", "2:1"),
    ("CRB-H-0100", "2/2", "Frontschale – Rückansicht, Schnitte, Formelemente", "A3", "2:1"),
    ("CRB-H-0110", "1/1", "Rückdeckel", "A3", "2:1"),
    ("CRB-H-0120", "1/1", "Taste HOCH", "A4", "5:1"),
    ("CRB-H-0121", "1/1", "Taste RUNTER", "A4", "5:1"),
    ("CRB-H-0122", "1/1", "Taste REC", "A4", "5:1"),
    ("CRB-H-0123", "1/1", "Schieber", "A4", "5:1"),
    ("CRB-H-0124", "1/1", "Lichtleiter", "A4", "10:1"),
    ("CRB-H-0125", "1/1", "Tasterbock links (2×)", "A4", "10:1"),
    ("CRB-H-0126", "1/1", "Tasterbock rechts", "A4", "10:1"),
    ("CRB-H-0130", "1/1", "Fensterscheibe", "A4", "2:1"),
    ("CRB-H-0200", "1/1", "Ladestation – Zusammenbau, Stückliste", "A3", "1:1"),
    ("CRB-H-0210", "1/1", "Ladeschale", "A3", "2:1"),
    ("CRB-H-0211", "1/1", "Dock-Deckel", "A4", "2:1"),
]


def verzeichnis():
    sh = Sheet("A4"); sh.frame()
    sh.title_block(dict(titel="Zeichnungssatz", untertitel="Verzeichnis, Cerebro Rev H", sachnr="CRB-H-ZV", werkstoff="–", masse="–",
                        massstab="–", toleranz="–", oberflaeche="–", doku_art="Zeichnungsverzeichnis", blatt="1/1"))
    sh.text(30, 24, "Zeichnungsverzeichnis Cerebro Rev H", h=5.0, bold=True)
    cols = [("Sachnummer", 30, "l"), ("Blatt", 13, "c"), ("Benennung", 92, "l"), ("Format", 15, "c"), ("Maßstab", 17, "c")]
    y = table(sh, 30, 30, cols, [list(r) for r in INDEX], h=2.2, rh=4.6)
    sh.notes(30, y + 6, [
        "Normen: Blattgrößen und Rahmen ISO 5457, Schriftfeld ISO 7200, Linien ISO 128,",
        "Ansichten und Schnitte ISO 128-30/-40, Projektionsmethode 1 (ISO 5456-2),",
        "Bemaßung ISO 129-1, Stückliste ISO 7573, Schaltzeichen DIN EN 60617,",
        "Kennzeichnung DIN EN IEC 81346-2, Schrift nach ISO 3098 (osifont).",
        "Maßgebend ist das 3D-Modell (STEP) je Teil; die Zeichnungen definieren",
        "Funktionsmaße, Toleranzen, Werkstoffe und Formelemente.",
    ], h=2.2, title=None)
    return save(sh, "CRB-H-ZV_Zeichnungsverzeichnis")


ALL = ["zv", "g1", "g2", "g3", "s1", "s2", "fs1", "fs2", "rd", "th", "tr", "rec", "sch", "ll", "bl", "br", "fs", "db", "ls", "dd"]


if __name__ == "__main__":
    which = sys.argv[1:] or ALL
    for w in which:
        {"fs1": frontschale_1, "fs2": frontschale_2, "rd": rueckdeckel, "th": lambda: taste_nav(True), "tr": lambda: taste_nav(False), "rec": taste_rec, "sch": schieber, "ll": lichtleiter, "bl": bock_links, "br": bock_rechts, "ls": ladeschale, "dd": dock_deckel, "fs": scheibe, "g1": ges_blatt1, "g2": ges_blatt2, "g3": ges_blatt3, "db": dock_bg, "s1": slp1, "s2": slp2, "zv": verzeichnis}[w]()
    for p in SHEETS:
        subprocess.run(["rsvg-convert", "-d", "110", "-p", "110", "-f", "png", "-o", p + ".png", p + ".svg"], check=True)
        print(p)
    if not sys.argv[1:]:
        from pypdf import PdfWriter
        wr = PdfWriter()
        for p in SHEETS:
            wr.append(p + ".pdf")
        wr.add_metadata({"/Title": "Cerebro Rev H – Zeichnungssatz", "/Author": "Lupus-atque-Corvus", "/Subject": "CC BY-NC 4.0"})
        wr.write(os.path.join(OUT, "Cerebro_RevH_Zeichnungssatz.pdf"))
