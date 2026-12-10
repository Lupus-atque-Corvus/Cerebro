"""Exportiert alle Teile von Rev H als STEP nach brep/ (Eingang fuer blaetter.py)."""
import os, sys, time, cadquery as cq
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
os.makedirs("brep", exist_ok=True)
import gehaeuse_revC as C, gehaeuse_revD as Dd, gehaeuse_revE as E, gehaeuse_revH as H
t=time.time()
P={}
P['frontschale']=H.front_shell_h()
P['rueckdeckel']=H.back_cover_h()
P['taste_hoch']=E.nav_cap("UP"); P['taste_runter']=E.nav_cap("DOWN"); P['taste_rec']=E.rec_cap()
P['schieber']=Dd.slider_knob(); P['lichtleiter']=E.light_guide()
P['bock_hoch']=E.block_left(C.NAV["UP"]); P['bock_runter']=E.block_left(C.NAV["DOWN"]); P['bock_rec']=E.block_right()
P['ladeschale']=H.dock_body(); P['dock_deckel']=H.dock_lid()
# Kaufteile / Referenz fuer Baugruppe
P['k_taster_hoch']=E.switch_left(C.NAV["UP"]); P['k_taster_runter']=E.switch_left(C.NAV["DOWN"]); P['k_taster_rec']=E.switch_right()
P['k_motor']=E.motor(); P['k_treiber']=H.driver_g(); P['k_akku']=E.battery(); P['k_band']=E.tape(); P['k_led']=E.led()
P['k_diode']=H.diode_g(); P['k_schrauben']=C.screws()
t2=H.target(H.CONT["PLUS"]).union(H.target(H.CONT["MINUS"])); P['k_zielkontakte']=t2
m=None
for x in H.MAGX: m=H.magnet_dev(x) if m is None else m.union(H.magnet_dev(x))
P['k_magnete']=m
dm=None
for x in H.MAGX: dm=H.magnet_dock(x) if dm is None else dm.union(H.magnet_dock(x))
P['k_dock_magnete']=dm
P['k_pogo']=H.pogo(H.CONT["PLUS"]).union(H.pogo(H.CONT["MINUS"]))
P['k_dock_platine']=H.dock_board(); P['k_usbc']=H.usb_breakout(); P['k_ptc']=H.ptc()
ref=E.reference()
print(list(ref.keys()))
b=None
for n,p in ref.items():
    if n in ("Lautsprecher_Bauraum",): continue
    b=p if b is None else b.union(p)
P['k_board']=b
# Platine ohne Fensterscheibe, Scheibe einzeln
b2=None
for n,p in ref.items():
    if n in ("Lautsprecher_Bauraum","Fensterscheibe"): continue
    b2=p if b2 is None else b2.union(p)
P['k_board2']=b2
P['k_scheibe']=cq.Workplane().box(30.2,30.2,0.5).translate((17.0,26.2,0.45))
P['scheibe']=cq.Workplane("XY").box(30.2,30.2,0.5).edges("|Z").chamfer(0.5)
for n,p in P.items():
    cq.exporters.export(p, f"brep/{n}.step")
# Ladestation in Tischlage (Deckel zusaetzlich flach gelegt)
for n,rot in (("ladeschale",(-45,)),("dock_deckel",(-45,90))):
    s=P[n].val()
    for a in rot:
        s=s.rotate(cq.Vector(0,0,0),cq.Vector(1,0,0),a)
    cq.exporters.export(cq.Workplane().add(s), f"brep/{n}_tab.step")
print("ok", round(time.time()-t,1),"s")
