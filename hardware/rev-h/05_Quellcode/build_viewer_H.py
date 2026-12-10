import base64, json
def b(p): return base64.b64encode(open(p, "rb").read()).decode()
O = "out/"
F = {
 "fo": "h_Frontschale_oben.stl", "fu": "h_Frontschale_unten.stl",
 "co": "h_Rueckdeckel_oben.stl", "cu": "h_Rueckdeckel_unten.stl",
 "up": "Cerebro_RevE_Taste_Hoch.stl", "dn": "Cerebro_RevE_Taste_Runter.stl",
 "rec": "Cerebro_RevE_Taste_REC.stl", "sli": "Cerebro_RevE_Schieber.stl",
 "led": "Cerebro_RevE_Lichtleiter.stl", "scr": "Cerebro_RevE_Schrauben.stl",
 "brd": "e_board.stl", "akku": "Cerebro_RevE_Akku.stl", "mot": "Cerebro_RevE_Vibrationsmotor.stl",
 "swU": "Cerebro_RevE_Taster_Hoch.stl", "swD": "Cerebro_RevE_Taster_Runter.stl", "swR": "Cerebro_RevE_Taster_REC.stl",
 "bU": "Cerebro_RevE_Tasterbock_Hoch.stl", "bD": "Cerebro_RevE_Tasterbock_Runter.stl", "bR": "Cerebro_RevE_Tasterbock_REC.stl",
 "drv": "Cerebro_RevH_Treiber.stl", "tgt": "Cerebro_RevH_Zielkontakte.stl", "magd": "Cerebro_RevH_Magnete_Geraet.stl", "dio": "Cerebro_RevH_Diode.stl", "dock": "Cerebro_RevH_Dock.stl", "dlid": "Cerebro_RevH_Dock_Deckel.stl", "pogo": "Cerebro_RevH_Dock_Federkontakte.stl", "dmag": "Cerebro_RevH_Dock_Magnete.stl", "dbrd": "Cerebro_RevH_Dock_Platine.stl", "dusb": "Cerebro_RevH_Dock_USBC.stl", "dptc": "Cerebro_RevH_Dock_PTC.stl", "zub": "Cerebro_RevH_Zubehoer.stl", "tape": "Cerebro_RevE_Klebeband.stl", "ledc": "Cerebro_RevE_LED.stl"}
D = {k: b(O + v) for k, v in F.items()}
W = json.load(open(O + "h_wiring.json"))

html = r'''<!DOCTYPE html>
<html lang="de"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Cerebro Rev H – Öse unten links, Halskordel, verrundete Kanten</title>
<meta name="claude:search" content="Interaktive 3D-Vorschau eines kleinen Sprachrekorder-Gehäuses als Explosionsansicht mit Ladeschale im 45-Grad-Keil, Pogo-Federkontakten, Magneten, Öse mit Karabiner und Halskordel, Halterungen, Platine, Akku, Tastern, Vibrationsmotor und farbigen Kabelwegen, dazu Stückliste und Verdrahtungsplan; sechs Farbvarianten V1 bis V6 und umschaltbaren Materialien (Kunststoff gestrahlt, FDM mit Schichtlinien, Aluminium eloxiert, Magnesium beschichtet). Drehen, zoomen, auseinanderziehen, schneiden. Produkt-Render-Look auf hellgrauem Studiohintergrund.">
<style>
:root{--bg:#c9ccd0;--panel:#f3f4f5;--line:#d3d6da;--tx:#17191c;--mut:#5b616b;--ac:#ff5a1f}
@media (prefers-color-scheme:dark){:root{--bg:#2a2d31;--panel:#1b1d20;--line:#30343a;--tx:#e8eaec;--mut:#959ba5}}
*{box-sizing:border-box}html,body{margin:0;height:100%;background:var(--bg);color:var(--tx);font:14px/1.4 system-ui,sans-serif}
#app{display:flex;flex-direction:column;height:100%}#cv{flex:1;min-height:0;position:relative;touch-action:none}
canvas{display:block;width:100%;height:100%}
@media (prefers-reduced-motion:reduce){*,*::before,*::after{animation:none!important;transition:none!important}}
</style></head><body><div id="app">
<style>
#tag{position:absolute;left:12px;top:10px;pointer-events:none}
#tag b{font:600 22px/1 ui-monospace,Menlo,monospace;letter-spacing:.04em}
#tag span{display:block;color:var(--mut);font:12px ui-monospace,Menlo,monospace;margin-top:4px;letter-spacing:.06em;text-transform:uppercase}
#load{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;color:var(--mut);font:12px ui-monospace,monospace}
</style>
<div id="cv"><div id="load">LADE MODELLE …</div><div id="tag"><b id="vt">V1</b><span id="vd"></span></div></div>
<style>
#ui{background:var(--panel);border-top:1px solid var(--line);padding:10px;max-height:48%;overflow:auto}
.row{display:flex;flex-wrap:wrap;gap:6px;margin-bottom:8px}
.v{display:flex;align-items:center;gap:6px;border:1px solid var(--line);background:transparent;color:var(--tx);border-radius:8px;padding:6px 9px;font:600 13px ui-monospace,monospace;cursor:pointer}
.v.on{outline:2px solid var(--tx);outline-offset:-1px}
.sw{display:inline-flex}.sw i{width:10px;height:14px;display:block}.sw i:first-child{border-radius:3px 0 0 3px}.sw i:last-child{border-radius:0 3px 3px 0}
button.b,select,label.t{background:transparent;color:var(--tx);border:1px solid var(--line);border-radius:8px;padding:7px 10px;font:inherit;cursor:pointer}
label.t{display:flex;align-items:center;gap:6px}
.sl{display:flex;align-items:center;gap:8px;margin-bottom:6px}.sl span{width:120px;color:var(--mut);font-size:12px}.sl input{flex:1}
#info{color:var(--mut);font-size:12px}
h4{margin:6px 0;font:600 11px ui-monospace,monospace;letter-spacing:.08em;color:var(--mut)}
</style>
<div id="ui">
<h4>VARIANTE</h4><div class="row" id="vars"></div>
<h4>MATERIAL</h4><div class="row"><select id="mat">
<option value="pa12">Kunststoff PA12 (SLS/MJF), gestrahlt</option>
<option value="fdm">Kunststoff ASA/PETG (FDM), Schicht 0,2</option>
<option value="alu">Aluminium 6061, gestrahlt + eloxiert</option>
<option value="mg">Magnesium AZ31, pulverbeschichtet</option>
</select></div>
<h4>ANSICHT</h4>
<div class="row">
<button class="b" data-v="iso">Iso</button><button class="b" data-v="front">Vorn</button><button class="b" data-v="back">Hinten</button>
<button class="b" data-v="left">Links</button><button class="b" data-v="right">Rechts</button><button class="b" data-v="top">Oben</button><button class="b" data-v="bottom">Unten</button>
</div>
<div class="row"><label class="t"><input type="checkbox" id="vg" checked>Gehäuse</label><label class="t"><input type="checkbox" id="vt2">Gehäuse transparent</label><label class="t"><input type="checkbox" id="vi" checked>Innenleben</label><label class="t"><input type="checkbox" id="vk" checked>Kabel</label><label class="t"><input type="checkbox" id="vdock" checked>Ladestation</label><label class="t"><input type="checkbox" id="vsh" checked>Schatten</label></div><div class="row"><button class="b" id="bx">Explosion</button><button class="b" id="bz">Zusammen</button><button class="b" data-v="isob">Iso hinten</button><button class="b" id="bp">Ladeposition 45°</button><button class="b" id="bq">Seitenansicht</button></div>
<div class="sl"><span>Explosion</span><input type="range" id="ex" min="0" max="40" step="0.5" value="24"></div>
<div class="sl"><span>Schnitt (X)</span><input type="range" id="cl" min="-5" max="40" step="0.5" value="40"></div>
<div id="info"></div>
<style>details{margin-top:10px;border-top:1px solid var(--line);padding-top:8px}summary{cursor:pointer;font:600 11px ui-monospace,monospace;letter-spacing:.08em;color:var(--mut)}
table{border-collapse:collapse;width:100%;font-size:12px;margin-top:6px}td,th{border-bottom:1px solid var(--line);padding:5px 4px;text-align:left;vertical-align:top}
.dot{display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:6px;border:1px solid #0003;vertical-align:-1px}
ol{padding-left:18px;margin:6px 0;font-size:13px}li{margin:3px 0}</style>
<details open><summary>KABEL (FARBE = LEITUNG)</summary><div id="wl"></div></details>
<details><summary>STÜCKLISTE</summary><table id="bom"><tr><th>Teil</th><th>Typ</th><th>Daten</th><th>Bestellnr.</th></tr></table></details>
<details><summary>BEFESTIGUNG INNENLEBEN</summary><ol>
<li>Platine: 4 × M2 × 14 von hinten durch Deckel-Dome und Platine in die Bosse der Frontschale. Die Dome pressen die Platine gegen die Bosse.</li>
<li>Taster Hoch/Runter: auf gedruckte Tasterböcke (2,0 mm) kleben, Böcke mit 2K-Epoxid auf die Platinen-Rückseite. Kanal unter dem Bock führt über die J1-Lötstellen.</li>
<li>Taster REC: auf Bock 0,6 mm auf dem TF-Halter kleben.</li>
<li>Akku: 4 Eckwinkel im Rückdeckel führen ihn, doppelseitiges Klebeband 0,3 mm hält ihn. Nicht klemmen. Stecker MX1.25 bleibt lösbar.</li>
<li>Vibrationsmotor: Klebepad in den Zentrierring des Rückdeckels. Litzen mit Schlaufe, damit der Deckel abnehmbar bleibt.</li>
<li>Treiber (AO3400A, Diode, 2 R) und Schottky-Diode: Schrumpfschlauch, in die Rahmen auf der Rückwand-Innenseite des Rückdeckels kleben (Treiber Xf 11 bis 16, Diode Xf 19 bis 22). Rahmen sind an den Enden für die Leitungen offen.</li>
<li>Lichtleiter + LED: Lichtleiter von innen einkleben (UV-Kleber), LED 0603 auf das Ende kleben.</li>
<li>Halter an der Frontschale: Kabelarm links unter J1 (4 Schlitze), 2 Kabelkämme rechts (2 Schlitze), Kamm oben für das LED-Paar, Hülse für Lichtleiter und LED. Schlitze sind nach hinten offen: Leitungen einlegen, Deckel schließt sie. Zielkontakte: 2 Bohrungen 1,42 mm in der Unterwand (Xf 8,13 und 25,91, D 8,6) mit Epoxid-Kragen innen.</li>
<li>Rückdeckel: Zentrierring Motor, 4 Akku-Eckwinkel, 2 Rahmen für Treiber und Diode, 4 Magnettaschen Ø3 × 2 in der Unterwand (Haut 0,6 mm, Xf 8,1 / 11,3 / 22,7 / 25,9, D 13,2). Keine Kordelkanäle mehr.</li>
<li>Kabelwege: links neben J1 nach unten, Kanal unten unter dem Akku, rechts hoch zu REC; LED-Paar oben über den Akku und um die Platinen-Oberkante. Ladekontakte: Leitungen von den Kontakten (D 8,6) nach hinten zu Diode und USB-C-Buchse.</li>
<li>Öse: feste Lasche an der linken Wand der Frontschale unten (Bohrung Ø4,4, Mitte Xf −7,7 / Yf 5,5 / D 4,5, Dicke 3,2). Karabiner mit Wirbelring hängt direkt ein. Kordel Ø4 mit Schieber und Endkappe durch den Ring ziehen, Halsschlinge mit Sollbruch-Verbinder (Breakaway) einsetzen. Karabiner, Ring, Schieber und Endkappe sind Kaufteile, nur gekürzt dargestellt.</li>
</ol></details>
<details><summary>VERDRAHTUNG SCHRITT FÜR SCHRITT</summary><ol>
<li>J1-Stiftleiste auslöten, Löcher mit Entlötlitze freimachen. Pin 1 am Siebdruck prüfen (Modell nimmt Pin 1 oben links an).</li>
<li>Taster: GPIO1 → HOCH, GPIO2 → RUNTER, GPIO3 → REC; zweiter Anschluss jedes Tasters an GND (Pin 6). Interne Pull-ups, aktiv LOW.</li>
<li>Motor: + an 3V3 (Pin 4), − an Drain AO3400A; Source an GND; Gate über 100 Ω an GPIO44 (Pin 12), 100 kΩ Gate→Source; 1N4148W parallel zum Motor (Kathode an +), 100 nF parallel.</li>
<li>LED: 3V3 → 100 Ω → Anode, Kathode → GPIO43 (Pin 11). LED leuchtet bei LOW.</li>
<li>Laden über Dock: Ladekontakt + (rechts, Xf 25,91) → Schottky B5819W (Anode) → Kathode an VBUS hinter der USB-C-Buchse; Ladekontakt − (links, Xf 8,13) → Blechgehäuse der USB-C-Buchse (GND). Die Diode verhindert, dass bei eingestecktem USB-Kabel 5 V an den offenen Kontakten liegen. Laden per Kabel bleibt über USB-C möglich.</li>
<li>Dock: USB-C-Breakout mit 5,1 kΩ an CC1/CC2 liegt im Bodendeckel (Schienen). VBUS → PTC 0,5 A → Federkontakt + (rechts); GND → Federkontakt − (links). Alle 4 Magnete im Dock gleich gepolt, im Gerät entgegengesetzt, damit sie anziehen. Federkontakte vorspannen 0,5 mm (Gerät liegt am Anschlag).</li>
<li>Nie Pins 7 und 9 (USB D−/D+) berühren. Jede Leitung mit Multimeter auf Kurzschluss zu VSYS/3V3 prüfen, bevor der Akku steckt.</li>
</ol></details>
</div></div>
<script>__THREE__</script><script>__OC__</script><script>__ROOM__</script>
<script>
const DATA=__DATA__;
const VARS=[
 {id:'V1',d:'Hellgrau / Dunkelgrau / Orange',body:'#b8bbbf',band:'#3a3d42',up:'#2a2c30',dn:'#2a2c30',rec:'#ff5a1f',sli:'#2a2c30',led:'#ffffff',cap:'rund'},
 {id:'V2',d:'Schwarz / Graphit / Rot',body:'#232427',band:'#3d4045',up:'#141517',dn:'#141517',rec:'#e3312b',sli:'#141517',led:'#ff3b30',cap:'eckig'},
 {id:'V3',d:'Off-White / Schwarz / Gelb',body:'#e6e1d5',band:'#1d1e20',up:'#1d1e20',dn:'#1d1e20',rec:'#f3c32f',sli:'#1d1e20',led:'#f3c32f',cap:'rund'},
 {id:'V4',d:'Dunkelblau / Graphit / Orange',body:'#2b3650',band:'#3b3d41',up:'#3d5fd6',dn:'#3d5fd6',rec:'#ff5a1f',sli:'#3d5fd6',led:'#ffffff',cap:'eckig'},
 {id:'V5',d:'Grau / Schwarz, bunte Tasten',body:'#a8acb0',band:'#2a2c30',up:'#f3c32f',dn:'#2a2c30',rec:'#ff5a1f',sli:'#3d7bd8',led:'#4cd964',cap:'rund'},
 {id:'V6',d:'Einfarbig Grau / Orange',body:'#9da1a6',band:'#9da1a6',up:'#2a2c30',dn:'#2a2c30',rec:'#ff5a1f',sli:'#ff5a1f',led:'#ffffff',cap:'eckig'}];
const MATS={
 pa12:{d:'Kunststoff PA12 gestrahlt',rough:.78,metal:0,tex:'grain',tile:3,bump:.035,clear:0},
 fdm:{d:'FDM, Schichtlinien sichtbar',rough:.55,metal:0,tex:'layers',tile:6.4,bump:.05,clear:0},
 alu:{d:'Alu eloxiert, glasperlgestrahlt',rough:.42,metal:.75,tex:'grain',tile:2,bump:.012,clear:0},
 mg:{d:'Magnesium, Pulverlack (Orangenhaut)',rough:.5,metal:0,tex:'peel',tile:8,bump:.03,clear:.25}};
function stl(b64){const s=atob(b64),n=s.length,u=new Uint8Array(n);for(let i=0;i<n;i++)u[i]=s.charCodeAt(i);
const dv=new DataView(u.buffer),t=dv.getUint32(80,true),p=new Float32Array(t*9);
for(let i=0;i<t;i++){let o=84+i*50+12;for(let k=0;k<9;k++){p[i*9+k]=dv.getFloat32(o,true);o+=4}}
const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.BufferAttribute(p,3));g.computeVertexNormals();
// Box-Projektion in mm, zweite Projektion fuer FDM (Frontflaechen ohne Schichten)
const uv=new Float32Array(t*6),uvf=new Float32Array(t*6),a=new THREE.Vector3(),bb=new THREE.Vector3(),c=new THREE.Vector3(),nn=new THREE.Vector3();
for(let i=0;i<t;i++){a.fromArray(p,i*9);bb.fromArray(p,i*9+3);c.fromArray(p,i*9+6);
nn.subVectors(c,bb).cross(new THREE.Vector3().subVectors(a,bb)).normalize();
const ax=Math.abs(nn.x),ay=Math.abs(nn.y),az=Math.abs(nn.z);
for(let k=0;k<3;k++){const x=p[i*9+k*3],y=p[i*9+k*3+1],zz=p[i*9+k*3+2];let U,V,Uf,Vf;
 if(az>=ax&&az>=ay){U=x;V=y;Uf=x;Vf=0.1}else if(ax>=ay){U=y;V=zz;Uf=y;Vf=zz}else{U=x;V=zz;Uf=x;Vf=zz}
 uv[i*6+k*2]=U;uv[i*6+k*2+1]=V;uvf[i*6+k*2]=Uf;uvf[i*6+k*2+1]=Vf}}
g.userData={uv,uvf};g.setAttribute('uv',new THREE.BufferAttribute(uv,2));return g}
function canvasTex(kind){const N=256,cv=document.createElement('canvas');cv.width=cv.height=N;const x=cv.getContext('2d'),im=x.createImageData(N,N);
const r=(i)=>{let h=Math.sin(i*127.1+311.7)*43758.5453;return h-Math.floor(h)};
for(let j=0;j<N;j++)for(let i=0;i<N;i++){let v;
 if(kind==='layers'){const ph=(j%8)/8;v=200+55*Math.cos(ph*6.283)+18*(r(i*7+j*911)-.5)}
 else if(kind==='peel'){const s=Math.sin(i*.09+Math.sin(j*.07)*2)*Math.sin(j*.11+Math.sin(i*.05)*2);v=128+70*s+25*(r(i+j*N)-.5)}
 else v=128+127*(r(i+j*N)-.5)*2;
 const o=(j*N+i)*4;im.data[o]=im.data[o+1]=im.data[o+2]=Math.max(0,Math.min(255,v));im.data[o+3]=255}
x.putImageData(im,0,0);const t=new THREE.CanvasTexture(cv);t.wrapS=t.wrapT=THREE.RepeatWrapping;return t}
const TEX={grain:canvasTex('grain'),layers:canvasTex('layers'),peel:canvasTex('peel')};
function screenTex(){const N=512,cv=document.createElement('canvas');cv.width=cv.height=N;const x=cv.getContext('2d');
x.fillStyle='#e4e1d8';x.fillRect(0,0,N,N);x.fillStyle='#d4372c';x.beginPath();x.arc(48,52,14,0,7);x.fill();
x.fillStyle='#111';x.font='bold 34px monospace';x.fillText('REC',74,64);
x.strokeStyle='#111';x.lineWidth=5;x.strokeRect(392,36,72,32);x.fillRect(466,44,8,16);x.fillRect(400,44,40,16);
for(let i=0;i<26;i++){const h=20+Math.abs(Math.sin(i*1.7)*90+Math.sin(i*.6)*40);x.fillRect(40+i*16,300-h,10,h)}
x.fillStyle='#e7b928';x.fillRect(40,340,60,60);x.fillStyle='#d4372c';x.fillRect(40,410,60,60);
x.fillStyle='#111';x.font='bold 64px monospace';x.fillText('00:12',130,440);x.font='bold 28px monospace';x.fillText('CEREBRO',130,380);
const t=new THREE.CanvasTexture(cv);t.anisotropy=4;return t}
const cv=document.getElementById('cv');
const R=new THREE.WebGLRenderer({antialias:true});R.setPixelRatio(Math.min(devicePixelRatio,2));R.localClippingEnabled=true;
R.outputEncoding=THREE.sRGBEncoding;R.toneMapping=THREE.ACESFilmicToneMapping;R.toneMappingExposure=0.85;R.shadowMap.enabled=true;R.shadowMap.type=THREE.PCFSoftShadowMap;
cv.prepend(R.domElement);
const sc=new THREE.Scene();sc.background=new THREE.Color(getComputedStyle(document.body).backgroundColor);
const pm=new THREE.PMREMGenerator(R);sc.environment=pm.fromScene(new THREE.RoomEnvironment(),0.04).texture;
const AL=45*Math.PI/180,CA=Math.cos(AL),SA=Math.sin(AL);const UP=new THREE.Vector3(0,CA,SA),FW=new THREE.Vector3(0,-SA,CA);let pose=false;
const cam=new THREE.PerspectiveCamera(30,1,1,2000);const C=new THREE.Vector3(17.3,24.4,-14);
const ctl=new THREE.OrbitControls(cam,R.domElement);ctl.target.copy(C);ctl.enableDamping=true;
const dl=new THREE.DirectionalLight(0xffffff,1.1);dl.position.set(50,140,90);dl.castShadow=true;dl.shadow.mapSize.set(2048,2048);
Object.assign(dl.shadow.camera,{left:-60,right:60,top:60,bottom:-60,near:10,far:400});dl.shadow.bias=-0.0005;dl.target.position.copy(C);sc.add(dl,dl.target);
sc.add(new THREE.HemisphereLight(0xffffff,0x888888,0.25));
const gpiv=new THREE.Object3D();sc.add(gpiv);const ground=new THREE.Mesh(new THREE.PlaneGeometry(400,400),new THREE.ShadowMaterial({opacity:.22}));ground.rotation.x=-Math.PI/2;ground.receiveShadow=true;gpiv.add(ground);gpiv.position.y=-2.75;
const plane=new THREE.Plane(new THREE.Vector3(-1,0,0),40);
function shellMat(){return new THREE.MeshPhysicalMaterial({color:0xffffff,side:THREE.DoubleSide,clippingPlanes:[plane]})}
function rubber(){return new THREE.MeshPhysicalMaterial({color:0xffffff,roughness:.82,metalness:0,bumpMap:TEX.grain,bumpScale:.02,sheen:.4,clippingPlanes:[plane]})}
const G={};for(const k in DATA)G[k]=stl(DATA[k]);
const mUp=shellMat(),mLo=shellMat();
const M={};function add(k,mat,grp){const m=new THREE.Mesh(G[k],mat);m.castShadow=true;m.receiveShadow=true;sc.add(m);M[k]=m;return m}
add('fo',mUp);add('co',mUp);add('fu',mLo);add('cu',mLo);
const mU=rubber(),mD=rubber(),mR=rubber(),mS=rubber();
add('up',mU);add('dn',mD);add('rec',mR);add('sli',mS);
const mL=new THREE.MeshPhysicalMaterial({color:0xffffff,emissive:0xffffff,emissiveIntensity:.9,roughness:.2,transmission:.3,clippingPlanes:[plane]});add('led',mL);
add('scr',new THREE.MeshPhysicalMaterial({color:0x9a9ea4,metalness:1,roughness:.32,clippingPlanes:[plane]}));
add('brd',new THREE.MeshStandardMaterial({color:0x1f6b45,roughness:.55,clippingPlanes:[plane]}));
const mm=(c,o)=>new THREE.MeshPhysicalMaterial(Object.assign({color:c,roughness:.5,metalness:0,clippingPlanes:[plane]},o||{}));
add('mot',mm(0xc9ccd1,{metalness:1,roughness:.28}));add('akku',mm(0x9aa8b8,{metalness:.6,roughness:.3,clearcoat:.6}));add('tape',mm(0xf0f0e8,{roughness:.9}));
for(const k of ['swU','swD','swR'])add(k,mm(0x1b1c1f,{roughness:.6}));for(const k of ['bU','bD','bR'])add(k,mm(0xff8a3d,{roughness:.8}));
add('zub',mm(0x2b2d31,{metalness:.9,roughness:.3}));add('drv',mm(0x111111,{roughness:.4,clearcoat:.5}));add('tgt',mm(0xd4af37,{metalness:1,roughness:.25}));add('magd',mm(0xb9bdc3,{metalness:1,roughness:.2}));add('dio',mm(0x222222,{roughness:.3}));
const mDock=shellMat();add('dock',mDock);add('dlid',mDock);add('pogo',mm(0xd4af37,{metalness:1,roughness:.25}));add('dmag',mm(0xb9bdc3,{metalness:1,roughness:.2}));add('dbrd',mm(0x1f6b45,{roughness:.55}));add('dusb',mm(0x2a2d33,{metalness:.5,roughness:.35}));add('dptc',mm(0xd9a400,{roughness:.5}));add('ledc',mm(0xffffff,{emissive:0xfff6d0,emissiveIntensity:1}));
// Display + Scheibe
const scr=new THREE.Mesh(new THREE.PlaneGeometry(27.8,27.8),new THREE.MeshStandardMaterial({map:screenTex(),roughness:.9,clippingPlanes:[plane]}));
scr.material.map.encoding=THREE.sRGBEncoding;scr.position.set(17.0,26.2,0.0);sc.add(scr);
const glass=new THREE.Mesh(new THREE.BoxGeometry(30.2,30.2,0.5),new THREE.MeshPhysicalMaterial({color:0xffffff,roughness:.04,metalness:0,transmission:1,thickness:.5,ior:1.5,transparent:true,opacity:.35,clippingPlanes:[plane]}));
glass.position.set(17.0,26.2,0.45);sc.add(glass);
let cur=5,mat='pa12';
const WD=__WIRES__;const WM=[];const LAY={f:0,p:.5,c:1.75,k:2.2,d:3.0};
const wg=new THREE.Group();sc.add(wg);
WD.wires.forEach(w=>{const m=new THREE.Mesh(new THREE.BufferGeometry(),new THREE.MeshPhysicalMaterial({color:w.col,roughness:.35,clearcoat:.8,clippingPlanes:[plane]}));m.castShadow=true;wg.add(m);
 w.pts.forEach(p=>{if(p[2]<3.4)p[3]='f'});WM.push([w,m])});
function wires(e){for(const [w,m] of WM){const v=w.pts.map(p=>new THREE.Vector3(p[0],p[1],-p[2]-e*LAY[p[3]]));
 const c=new THREE.CatmullRomCurve3(v,false,'centripetal',.5);m.geometry.dispose();m.geometry=new THREE.TubeGeometry(c,Math.max(24,v.length*14),(w.r||0.22),8,false)}}
const wl=document.getElementById('wl');WD.wires.forEach(w=>{const d=document.createElement('div');d.style.fontSize='13px';d.style.margin='3px 0';d.innerHTML='<span class="dot" style="background:'+w.col+'"></span>'+w.name;wl.appendChild(d)});
const bt=document.getElementById('bom');WD.bom.forEach(r=>{const tr=document.createElement('tr');r.forEach(c=>{const td=document.createElement('td');td.textContent=c;tr.appendChild(td)});bt.appendChild(tr)});
function applyMat(){const m=MATS[mat],t=TEX[m.tex];
 for(const mm of [mUp,mLo]){mm.roughness=m.rough;mm.metalness=m.metal;mm.bumpMap=t;mm.bumpScale=m.bump;mm.clearcoat=m.clear;mm.clearcoatRoughness=.4;mm.needsUpdate=true}
 t.repeat.set(1/m.tile,1/m.tile);
 for(const k of ['fo','fu','co','cu']){const g=G[k];g.setAttribute('uv',new THREE.BufferAttribute(mat==='fdm'?g.userData.uvf:g.userData.uv,2))}}
function applyVar(){const v=VARS[cur];
 const col=h=>new THREE.Color(h).convertSRGBToLinear();
 mUp.color=col(v.body);mLo.color=col(v.band);mU.color=col(v.up);mD.color=col(v.dn);mR.color=col(v.rec);mS.color=col(v.sli);
 mL.color=col(v.led);mL.emissive=col(v.led);
 
 document.getElementById('vt').textContent=v.id;document.getElementById('vd').textContent=v.d+' · '+MATS[mat].d;
 document.querySelectorAll('.v').forEach((b,i)=>b.classList.toggle('on',i===cur))}
const vb=document.getElementById('vars');
VARS.forEach((v,i)=>{const b=document.createElement('button');b.className='v';
 b.innerHTML='<span class="sw"><i style="background:'+v.body+'"></i><i style="background:'+v.band+'"></i><i style="background:'+v.rec+'"></i></span>'+v.id;
 b.onclick=()=>{cur=i;applyVar()};vb.appendChild(b)});
document.getElementById('mat').onchange=e=>{mat=e.target.value;applyMat();applyVar();info()};
function upd(){const e=+ex.value;const Z=(k,f)=>{M[k].position.z=-e*f};const g=document.getElementById('vg').checked,tr=document.getElementById('vt2').checked,inn=document.getElementById('vi').checked;
 for(const k of ['fo','fu','co','cu','up','dn','rec','sli','scr'])M[k].visible=g;
 for(const mt of [mUp,mLo]){mt.transparent=tr;mt.opacity=tr?.22:1;mt.depthWrite=!tr}
 for(const k of ['brd','akku','mot','swU','swD','swR','bU','bD','bR','drv','tape','ledc','tgt','magd','dio'])M[k].visible=inn;
 const dk=document.getElementById('vdock').checked;for(const k of ['dock','dlid','pogo','dmag','dbrd','dusb','dptc'])M[k].visible=dk;for(const k of ['dock','dlid','pogo','dmag','dbrd','dusb','dptc'])Z(k,3.0);M.dlid.position.y=-CA*e*.4;M.dlid.position.z=-e*3.0-SA*e*.4;scr.visible=inn;
 wg.visible=document.getElementById('vk').checked;M.zub.visible=document.getElementById('vk').checked;for(const [w,m] of WM)m.visible=!w.name.startsWith('Dock')||document.getElementById('vdock').checked;

 for(const k of ['co','cu','scr','magd','drv','dio'])Z(k,2.2);Z('mot',1.75);Z('tape',1.5);Z('akku',1.15);
 for(const k of ['brd','swU','swD','swR','bU','bD','bR'])Z(k,.5);scr.position.z=-e*.5;
 for(const k of ['up','dn'])M[k].position.x=-e*0.35;for(const k of ['rec','sli'])M[k].position.x=e*0.35;
 M.led.position.z=0;M.ledc.position.z=0;glass.position.z=0.45;
 wires(e);plane.constant=+cl.value;dl.castShadow=document.getElementById('vsh').checked}
for(const id of ['vg','vt2','vi','vk','vdock','vsh','ex','cl'])document.getElementById(id).addEventListener('input',upd);
const WT={'pa12':'≈ 12 g Gehäuse','fdm':'≈ 13 g Gehäuse','alu':'≈ 32 g Gehäuse','mg':'≈ 21 g Gehäuse'};
function info(){document.getElementById('info').textContent='Rev H · außen 40,0 × 54,2 × 17,4 mm · Ladeschale 52,4 × ca. 43 × 37 mm (45°-Keil) · '+WT[mat]+'. Tasten mittig: Hoch Yf 29,4 / Runter 18,9 links, REC Yf 26,0 rechts. Grün Platine, orange Tasterböcke, blaugrau Akku (Platzhalter max. 20,7 × 34 × 6), Chrom Motor, schwarz Treiber. Zweifarbig = Farbzone, Bauteil einteilig. Schnitt-Regler ganz rechts = aus.'}
const V={front:[0,0,1],back:[0,0,-1],top:[0,1,0.001],bottom:[0,-1,0.001],right:[1,0,0],left:[-1,0,0],iso:[0.75,0.35,1],isob:[-1.3,0.6,-0.55]};
function setPose(on){pose=on;cam.up.copy(on?UP:new THREE.Vector3(0,1,0));if(on){gpiv.quaternion.setFromUnitVectors(new THREE.Vector3(0,1,0),UP);gpiv.position.copy(UP).multiplyScalar(-20.0);dl.position.copy(C).addScaledVector(UP,150).addScaledVector(FW,90).add(new THREE.Vector3(60,0,0))}else{gpiv.quaternion.identity();gpiv.position.set(0,-2.75,0);dl.position.set(50,140,90)}}
function view(n){if(n==='pose'||n==='side'){setPose(true);C.set(17.3,6,-22);const d=n==='side'?new THREE.Vector3(1,0,0):new THREE.Vector3(0.8,0,0).addScaledVector(UP,0.5).addScaledVector(FW,1.0).normalize();cam.position.copy(C).addScaledVector(d,(cam.aspect<0.8?260:200));ctl.target.copy(C);ctl.update();return}
 setPose(false);C.set(17.3,24.4,-14);C.z=-7-(+ex.value)*1.5;const v=new THREE.Vector3(...V[n]).normalize().multiplyScalar((cam.aspect<0.8?235:185)*(+ex.value>5?2.3:1));cam.position.copy(C).add(v);ctl.target.copy(C);ctl.update()}
document.getElementById('bx').onclick=()=>{ex.value=24;upd()};document.getElementById('bz').onclick=()=>{ex.value=0;upd()};
document.getElementById('bp').onclick=()=>{ex.value=0;document.getElementById('vdock').checked=true;upd();view('pose')};document.getElementById('bq').onclick=()=>{ex.value=0;document.getElementById('vdock').checked=true;upd();view('side')};
document.querySelectorAll('button[data-v]').forEach(b=>b.onclick=()=>view(b.dataset.v));
function rs(){const w=cv.clientWidth,h=cv.clientHeight;R.setSize(w,h,false);cam.aspect=w/h;cam.fov=w/h<0.8?40:30;cam.updateProjectionMatrix()}
addEventListener('resize',rs);rs();applyMat();applyVar();upd();info();view('isob');document.getElementById('load').remove();
(function loop(){requestAnimationFrame(loop);ctl.update();R.render(sc,cam)})();
</script></body></html>'''
h = html.replace("__DATA__", json.dumps(D)).replace("__WIRES__", json.dumps(W, ensure_ascii=False))
h = h.replace("__THREE__", open("three.min.js").read()).replace("__OC__", open("oc.js").read()).replace("__ROOM__", open("roomenv.js").read())
open("out/viewer_revH.html", "w").write(h)
print(len(h))
