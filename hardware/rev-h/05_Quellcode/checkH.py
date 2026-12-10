import warnings; warnings.filterwarnings("ignore")
import math
import gehaeuse_revH as G
from gehaeuse_revH import *
fs, bc = G.front_shell_h(), G.back_cover_h()
caps = {"up": E.nav_cap("UP"), "dn": E.nav_cap("DOWN"), "rec": E.rec_cap(), "sli": Dd.slider_knob(), "lg": E.light_guide(), "scr": C.screws()}
inner = {"swU": E.switch_left(C.NAV["UP"]), "swD": E.switch_left(C.NAV["DOWN"]), "swR": E.switch_right(), "bU": E.block_left(C.NAV["UP"]),
         "bD": E.block_left(C.NAV["DOWN"]), "bR": E.block_right(), "mot": E.motor(), "drv": G.driver_g(), "akku": E.battery(), "tape": E.tape(),
         "led": E.led(), "tgtP": G.target(CONT["PLUS"]), "tgtM": G.target(CONT["MINUS"]), "dio": G.diode_g()}
for i, x in enumerate(MAGX):
    inner[f"mag{i}"] = G.magnet_dev(x)
dock = {"dock": G.dock_body(), "lid": G.dock_lid(), "pogP": G.pogo(CONT["PLUS"]), "pogM": G.pogo(CONT["MINUS"]), "dbrd": G.dock_board(),
        "usb": G.usb_breakout(), "ptc": G.ptc()}
for i, x in enumerate(MAGX):
    dock[f"dm{i}"] = G.magnet_dock(x)
ref = {k: v for k, v in E.reference().items()}
def iv(a, b):
    r = a.intersect(b); return r.val().Volume() if r.vals() else 0
allp = {"FS": fs, "BC": bc, **caps, **inner, **dock, **{"R_" + k: v for k, v in ref.items() if k != "Lautsprecher_Bauraum"}}
ks = list(allp)
bb = {k: v.val().BoundingBox() for k, v in allp.items()}
def ov(a, b):
    A, B = bb[a], bb[b]; return A.xmin < B.xmax and B.xmin < A.xmax and A.ymin < B.ymax and B.ymin < A.ymax and A.zmin < B.zmax and B.zmin < A.zmax
n = 0
for i in range(len(ks)):
    for j in range(i + 1, len(ks)):
        a, b = ks[i], ks[j]
        if a.startswith("R_") and b.startswith("R_"): continue
        if not ov(a, b): continue
        v = iv(allp[a], allp[b])
        if v > 0.01: print("KOLL", a, b, round(v, 3)); n += 1
for k, v in inner.items():
    w = iv(v, ref["Lautsprecher_Bauraum"])
    if w > 0.01: print("KOLL Lautsprecher", k, round(w, 3)); n += 1
print("Kollisionen:", n, "valid", fs.val().isValid(), bc.val().isValid(), dock["dock"].val().isValid(), dock["lid"].val().isValid())
from cadquery import Vector
solids = {k: v.val() for k, v in allp.items()}; solids["R_LS"] = ref["Lautsprecher_Bauraum"].val()
SKIP={'GPIO1 → Taster HOCH','GPIO2 → Taster RUNTER','GND → Taster HOCH/RUNTER (Brücke)','GND → Taster RUNTER','GPIO3 → Taster REC','3V3 → Motor +','3V3 → R 100 Ω → LED (Anode)','GPIO43 → LED (Kathode, aktiv LOW)'}
for w in G.wires_g() + G.dock_wires:
    if w['name'] in SKIP: continue
    pts = [(p[0], p[1], -p[2]) for p in w["pts"]]
    L = [0]
    for a, b in zip(pts, pts[1:]): L.append(L[-1] + math.dist(a, b))
    tot = L[-1]; hits = set()
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        seg = math.dist(a, b); nn = max(1, int(seg / 0.3))
        for k in range(nn + 1):
            t = k / nn; s = L[i] + t * seg
            if s < 1.2 or s > tot - 1.2: continue
            q = Vector(*(a[m] + (b[m] - a[m]) * t for m in range(3)))
            for nm, so in solids.items():
                bx = so.BoundingBox()
                if not (bx.xmin - .1 < q.x < bx.xmax + .1 and bx.ymin - .1 < q.y < bx.ymax + .1 and bx.zmin - .1 < q.z < bx.zmax + .1): continue
                if so.isInside(q, 0.05): hits.add(nm)
    print(("OK  " if not hits else "TREFFER ") + w["name"], sorted(hits) if hits else "")
acc = G.accessories()
for nm, so in {"FS": fs, "BC": bc, "dock": dock["dock"], "lid": dock["lid"], "ring_acc": None}.items():
    if so is None: continue
    print("ACC vs", nm, round(iv(acc, so), 3))
for nm, so in {"up": caps["up"], "dn": caps["dn"], "rec": caps["rec"], "sli": caps["sli"]}.items():
    print("ACC vs", nm, round(iv(acc, so), 3))
print("LUG vs dock", round(iv(G.lug(), dock["dock"]), 3), "vs lid", round(iv(G.lug(), dock["lid"]), 3))
