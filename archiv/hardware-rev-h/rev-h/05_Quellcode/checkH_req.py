import warnings; warnings.filterwarnings("ignore")
import gehaeuse_revH as H
from gehaeuse_revH import *
import cadquery as cq
fs, bc = H.front_shell_h(), H.back_cover_h()
def iv(a,b):
    r=a.intersect(b); return round(r.val().Volume(),3) if r.vals() else 0
def bx(x0,x1,y0,y1,d0,d1): return box(x0,x1,y0,y1,d0,d1)
print("IN", IN_X0, IN_X1, IN_Y0, IN_Y1, "D_FRONT_IN", C.D_FRONT_IN if hasattr(C,'D_FRONT_IN') else None)
tests = {
 "FPC-Biegung frei (Xf8.3-23.3,Yf3.48-4.78,D0-2.6, +0.5 Luft)": bx(8.3,23.3,3.0,5.3,0,2.6),
 "Display-Panel+Unterbau Mitte (Xf1.1-32.9,Yf4.78-42.1,D0-3.5)": bx(1.1,32.9,4.78,42.1,0.0,3.5),
 "Antenne Keep-out (Xf0.5-8.5,Yf39.5-43.1,D4.5-10)": bx(0.5,8.5,39.5,43.1,4.5,10),
 "Lautsprecher Bauraum (Xf9.5-24.5,Yf42.4-49,D0.5-9)": bx(9.5,24.5,42.4,49.0,0.5,9.0),
 "USB-C Buchse+0.2 (Xf11.05-22.99,Yf0-7.4,D2.68-6.32) ohne Wandausschnitt": bx(11.05,22.99,0.0,7.4,2.68,6.32),
 "PCB +0.3 Rand (Xf-0.3..34.3,Yf-0.3..48.1,D3.4-4.6)": bx(-0.3,34.3,-0.3,48.1,3.4,4.6),
 "J1 + 0.3": bx(0.25,7.95,14.2,30.54,4.5,13.5),
}
for k,v in tests.items():
    print(k, "FS", iv(fs,v), "BC", iv(bc,v))
# Akku vs Antenne
print("Akku X 9.7-30.4 vs Antenne X 1.17-7.32: Abstand", 9.7-7.32)
# Mindestwand: Boden Y
print("Wand unten", IN_Y0-OUT_Y0, "links", IN_X0-OUT_X0)
# Lasche Abstand zu Tasten links
print("Lasche Y 1.5-9.5; Taste Runter Yf", C.NAV)
