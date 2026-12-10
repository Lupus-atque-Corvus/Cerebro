import warnings; warnings.filterwarnings("ignore")
import math
import gehaeuse_revH as G
from gehaeuse_revH import *
from cadquery import Vector
fs, bc = G.front_shell_h(), G.back_cover_h()
caps = {"up": E.nav_cap("UP"), "dn": E.nav_cap("DOWN"), "rec": E.rec_cap(), "sli": Dd.slider_knob(), "lg": E.light_guide(), "scr": C.screws()}
inner = {"swU": E.switch_left(C.NAV["UP"]), "swD": E.switch_left(C.NAV["DOWN"]), "swR": E.switch_right(), "bU": E.block_left(C.NAV["UP"]),
         "bD": E.block_left(C.NAV["DOWN"]), "bR": E.block_right(), "mot": E.motor(), "drv": G.driver_g(), "akku": E.battery(), "tape": E.tape(),
         "led": E.led(), "dio": G.diode_g()}
ref = {k: v for k, v in E.reference().items()}
allp = {"FS": fs, "BC": bc, **caps, **inner, **{"R_" + k: v for k, v in ref.items()}}
solids = {k: v.val() for k, v in allp.items()}
for w in G.wires_g():
    if not (w['name'].startswith('3V3 → R') or w['name'].startswith('GPIO43')): continue
    pts = [(p[0], p[1], -p[2]) for p in w["pts"]]
    L=[0]
    for a,b in zip(pts,pts[1:]): L.append(L[-1]+math.dist(a,b))
    tot=L[-1]; hits=set(); ant=0
    for i,(a,b) in enumerate(zip(pts,pts[1:])):
        seg=math.dist(a,b); nn=max(1,int(seg/0.3))
        for k in range(nn+1):
            t=k/nn; s=L[i]+t*seg
            q=Vector(*(a[m]+(b[m]-a[m])*t for m in range(3)))
            if 0.5<=q.x<=8.5 and 39.5<=q.y<=43.1 and -q.z>4.5: ant+=1
            if s<1.2 or s>tot-1.2: continue
            for nm,so in solids.items():
                bx=so.BoundingBox()
                if not (bx.xmin-.1<q.x<bx.xmax+.1 and bx.ymin-.1<q.y<bx.ymax+.1 and bx.zmin-.1<q.z<bx.zmax+.1): continue
                if so.isInside(q,0.05): hits.add(nm)
    print(("OK  " if not hits else "TREFFER ")+w['name'], sorted(hits), "Antennenzone-Punkte:", ant)
