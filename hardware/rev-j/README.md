# Cerebro Hardware Rev J: Konzept (Roadmap H1)

Stand 21.12.2026. Rev J löst Rev H ab (archiviert, nie gebaut). Neu sind drei Dinge:
- Das Gerät wird im **Querformat** genutzt.
- Eine **Zusatzplatine** wird auf das Waveshare-Board **gesteckt** und trägt alle Zusatzteile.
- Der **Akku** ist größer.

Grundlage sind das STEP-Modell und der Schaltplan des S/W-Boards (`hardware/basis-board/`). Alle Maße unten sind Hüllquader aus dem STEP und werden nach der Lieferung am echten Board geprüft (H2).

## 1. Ergebnis in Kürze

| | Rev H (archiviert) | **Rev J (Variante P)** |
|---|---|---|
| Lage | Hochformat | **Querformat**, Display mittig |
| Zusatzteile | 18 Litzen an den Pads der ausgelöteten J1 | **eine Platine, auf J1 gesteckt**, dazu zwei kurze Litzen (PWR, VBUS) |
| Akku | höchstens 20,7 × 34 × 6 mm, rund 400 mAh | **Zelle 602535: 6 × 25 × 35 mm, 600 mAh** |
| Außenmaß | 40,0 × 54,2 × 17,4 mm | **53,9 × 39,4 × 20,1 mm** (quer × hoch × dick) |
| Tasten | HOCH und RUNTER links, REC rechts (seitlich) | **alle an der Oberkante**: HOCH, RUNTER links; REC mit LED rechts der Mitte |
| Ein/Aus | Schieber drückt mechanisch auf den PWR-Taster | Schiebeschalter links oben, elektrisch parallel zu PWR |
| BOOT | kein Zugang | Nadelloch in der Unterkante, direkt auf den BOOT-Taster des Boards |
| Vibration | ERM über MOSFET an GPIO44 | **Haptik-Treiber DRV2605L an I²C** mit LRA |
| Status-LED | GPIO43, flackert bei jedem Reset (Issue #7) | **GPIO44**, beim Booten ruhig |
| Laden | Mill-Max-Kontakte unten, 4 Magnete, Litzen | Ladekontakte unten rechts auf der Zusatzplatine, Magnete im Gehäuseboden, Laden weiter auch per USB-C |

![Bauraum Variante P](bilder/bauraum_platte.png)

## 2. Bauraum aus dem STEP des S/W-Boards

Koordinaten wie im STEP (in `cad/bauraum.py` erklärt):
- x läuft quer über die Platine; x = 34 ist die Kante mit J1.
- y läuft längs; y = −4 ist die USB-C-Kante.
- z zeigt nach hinten; die Rückseite der Hauptplatine liegt bei z = 0.

Im Querformat zeigt x = 34 nach oben und USB-C nach links.

| Teil | Lage (x, y, z in mm) | Bedeutung für Rev J |
|---|---|---|
| J1, SMD-Buchse 2 × 6, Raster 2,54 | x 26,4..33,5, y 10,5..26,2, **z 0..9,0** | Die Zusatzplatine steckt mit einer SMD-Stiftleiste darauf. Deren Träger ist 2,05 mm hoch, die Unterseite der Zusatzplatine liegt also bei z 11,05 |
| BOOT, PWR (seitliche Taster) | x −0,6..3,5, y 13,7..18,3 bzw. 3,2..7,8, z bis 3,3 | zeigen im Querformat nach unten; BOOT bleibt per Nadelloch erreichbar, PWR wird vom Schieber ersetzt |
| J6 Akku, J2 Lautsprecher (MX1.25) | x 30..34, y 0,7..8,3 bzw. 27,6..35,2, z bis 5,5 | liegen unter der Zusatzplatine; die Kabel laufen darunter |
| microSD, ESP32, Spule L1 | z bis 1,85, 0,88 bzw. 2,8 | die Zelle liegt auf Isolierfolie darüber |
| USB-C | x 11,2..22,8, y −4..3,2 | bleibt links zugänglich |
| Antenne | x 26,7..32,8, y 36,6..38,6 | Sperrzone plus 4 mm: kein Kupfer, kein Akku, kein Motor |
| Display | x 1,1..32,9, y −0,5..38,1, z −4,5..−1,0 | Sichtfenster vorn wie bisher |

## 3. Varianten und Entscheidung

`cad/bauraum.py` rechnet die Varianten mit echten Zellen und mit Kollisionsprüfung durch. Die Zellen haben eine Schutzschaltung und sind in der EU lieferbar.

| Variante | Aufbau | Außenmaß | Zelle | Kapazität | Urteil |
|---|---|---|---|---|---|
| **P Platte** | Zusatzplatine im Umriss der Hauptplatine auf J1. Die Zelle liegt darunter im Raum über den Bauteilen, alle Teile hängen an der Unterseite | **53,9 × 39,4 × 20,1** | 602535 | **600 mAh** | **gewählt**: aufgesteckt, kein Eingriff am Board, 50 % mehr Kapazität bei 2,7 mm mehr Dicke als Rev H |
| D Deck | Zusatzplatine 3 mm größer als das Board, die Zelle liegt obendrauf | 53,9 × 45,2 × 26,9 | 653040 | 800 mAh | Option für längere Laufzeit: doppelte Kapazität, aber 6,8 mm dicker und 5,8 mm höher als P |
| D Deck, große Zelle | wie D | 53,9 × 45,2 × 28,4 | 803040 | 1000 mAh | wie D |
| R Rahmen | Zusatzplatine mit Fenster, Zelle bis auf die Hauptplatine | 53,9 × 39,4 × 22,1 | 902030 (EEMB) | 500 mAh | verworfen: dicker als P bei weniger Kapazität; eine passende 10-mm-Zelle gibt es nicht als Standardteil |
| F Flach | J1 einmalig auslöten, Zusatzplatine fest verlöten | rund 18 mm dick | – | – | verworfen: braucht Heißluft am Board, widerspricht „einfach dran machen“ |

Warum P:
- Das Gerät bleibt handlich.
- Die Platine wird nur gesteckt.
- Der Akku wächst um die Hälfte.

Wem die Laufzeit wichtiger ist als die Größe, nimmt D. Die Entscheidung fällt vor dem Layout (H4), weil P und D verschiedene Platinenumrisse haben. Laufzeitmessung in H8.

Grenzen von P: Unter der Platte stehen höchstens 25,3 × 36 × 7,1 mm für die Zelle zur Verfügung. Die Grenzen setzen J1, die Antennen-Sperrzone und die Unterseite der Zusatzplatine. Eine 7-mm-Zelle in diesem Format brächte rund 650 mAh, ist aber kein gängiges Maß.

### Schichtaufbau P (z in mm, vorn negativ)

| z | Schicht |
|---|---|
| −6,1 .. −4,7 | Frontwand 1,4 mit Sichtfenster |
| −4,5 .. −1,0 | Display mit Schaumträger, Lautsprecher daneben |
| −1,0 .. 0 | Hauptplatine |
| 0 .. 3,3 | Bauteile der Hauptplatine (höchstes unter der Zelle: Taster BOOT und PWR) |
| 3,6 .. 9,6 | Zelle 602535 auf Isolierfolie |
| 9,0 .. 11,05 | J1 mit Stiftleiste; an der Unterseite der Zusatzplatine hängen Taster, LED, Schieber, Ladekontakte, LRA und DRV2605L |
| 11,05 .. 12,05 | Zusatzplatine |
| 12,35 .. 13,95 | Rückwand 1,6 |

## 4. Bedienung und Ergonomie

Vorderansicht quer, die Lage der Teile:
- **Oberkante**, von links: HOCH, RUNTER, dann die Stiftleiste (ohne Bedienteile), dann REC (größere Kappe, gerillt) mit der LED direkt daneben.
- **Links**: oben der Ein/Aus-Schieber, mittig USB-C, unten die Mikrofonöffnung.
- **Unten**: mittig das Nadelloch für BOOT, rechts die Ladekontakte mit den Magneten links und rechts davon.
- Rechts oben bleibt die Antenne frei.

Warum so:
- **Griff von oben.** Der Zeigefinger liegt auf der Oberkante, und REC rechts der Mitte ist blind zu finden. Die Fußzeile der Oberfläche zeigt schon heute „zwei kleine Tasten links, REC rechts“ (Entwurf 1). Die LED neben REC zeigt die Aufnahme dort an, wo der Finger ist.
- **Board-Taster.** BOOT und PWR zeigen im Querformat nach unten, also auf die Standfläche im Dock. PWR wird deshalb durch den Schieber ersetzt (Auftrag). BOOT braucht man nur im Notfall und erreicht ihn mit einer Büroklammer durch das Nadelloch, ohne Litze.
- **Schieber statt Taster.** Ein/Aus ist ein rastender Schieber, Einschaltlogik `schieber` (Spezifikation 4). Stellung EIN hält PWR auf LOW, das Board läuft. Bei Stellung AUS fährt die Firmware herunter und gibt GPIO17 frei. Den Akku trennt der Schieber nicht, das Laden geht auch ausgeschaltet.
- **Unterkante nur fürs Dock.** Unten liegen nur Ladekontakte und das Nadelloch. Das Gerät steht im Dock quer auf seiner Unterkante und dient dort als Tischanzeige.
- **Annahme Rechtshänder.** Die Bedienung für die rechte Hand ist Annahme. Die Passprobe (G5) prüft sie; die Lage der Tasten lässt sich auf der Platte noch verschieben.

## 5. Zusatzplatine: Elektrik

```
            Hauptplatine (Waveshare)                         Zusatzplatine (Rev J)
 J1  1 GPIO1  ───────────────────────────────────────────▶  HOCH   (Taster gegen GND, interner Pull-up, weckt)
 J1  3 GPIO2  ───────────────────────────────────────────▶  RUNTER (Taster gegen GND, weckt)
 J1  5 GPIO3  ───────────────────────────────────────────▶  REC    (Taster gegen GND, weckt)
 J1 12 GPIO44 ───────────────────────────────────────────▶  Status-LED rot, aktiv LOW, 100 kΩ Pull-up
 J1 11 GPIO43 ◀── Teiler 100 kΩ / 100 kΩ ◀───────────────── VBUS (USB-C oder Dock liegt an)
 J1 8/10 I²C  ◀──────────────────────────────────────────▶  DRV2605L (0x5A) ──▶ LRA
 J1  4 3V3, 6 GND ───────────────────────────────────────▶  Versorgung
 J1  2 VSYS, 7/9 USB D−/D+                                   nicht angeschlossen
 Litze PWR-Pad (Key2, GPIO18) ◀──────────────────────────── Ein/Aus-Schieber (EIN = gegen GND)
 Litze VBUS (C33 oder USB-C) ◀── Schottky ◀── TVS ◀──────── Ladekontakt +   (Ladekontakt − an GND)
 BOOT-Taster des Boards ◀── Nadelloch im Gehäuse (kein Teil auf der Zusatzplatine)
```

| Signal | GPIO | Rev H (bisher) | Rev J | Grund |
|---|---|---|---|---|
| HOCH, RUNTER, REC | 1, 2, 3 | Taster | Taster auf der Zusatzplatine | unverändert, RTC-fähig zum Wecken |
| Status-LED | 44 | Motor-Gate | **LED, aktiv LOW** | GPIO44 ist UART0-RX und beim Booten ein Eingang mit Pull-up. Die LED bleibt aus und flackert nicht (Issue #7) |
| VBUS-Erkennung | 43 | Status-LED | **Eingang über Teiler** | GPIO43 ist UART0-TX und gibt beim Booten das ROM-Log aus; hinter 100 kΩ stört das nicht. Die Firmware erkennt so Laden und Dock |
| Haptik | I²C | ERM über AO3400A | **DRV2605L mit LRA** | Ohne freien GPIO bleibt nur I²C. Dazu kommen fertige Effekte, aktives Bremsen und weniger Strom. Die Adresse 0x5A ist frei (belegt: 0x18, 0x51, 0x70) |
| Ein/Aus | PWR (18) | Schieber drückt den Board-Taster | **Schiebeschalter parallel zum PWR-Taster** | elektrisch statt mechanisch, kein Spiel |
| BOOT | 0 | kein Zugang | Nadelloch auf den Board-Taster | keine Litze, kein Teil |

Verworfene Alternative: ERM-Motor mit AO3400A an GPIO44 beibehalten. Das wäre billiger (Basic-Teil) und ginge ohne neuen Treiber. Dann müsste die LED aber auf GPIO43 bleiben, und Issue #7 bliebe offen; ein anderer ruhiger Pin liegt nicht an J1.

Schutz und Details:
- **Ladekontakte.** Sie liegen offen. Die Schottky-Diode hält sie spannungsfrei, wenn USB steckt, und die TVS-Diode fängt Entladungen ab. Ohne USB und ohne Dock sind die Kontakte tot.
- **Haptik.** EN des DRV2605L liegt fest auf 3V3, weil kein Pin mehr frei ist. Zwischen den Effekten schaltet die Firmware den Treiber per Register in Standby; den Standby-Strom prüft H3 im Datenblatt. „Motor nie während einer Aufnahme“ setzt weiter die Firmware durch.
- **I²C.** Keine Pull-ups auf der Zusatzplatine, das Board hat 4,7 kΩ (R20, R70).
- **Testpunkte.** 3V3, GND, VBUS, I²C und alle Tasten auf der Unterseite der Zusatzplatine.
- **Akku.** Er bleibt am Stecker J6 der Hauptplatine (MX1.25). Die Zellen kommen mit anderem Stecker: Kabel umkrimpen und **die Polarität vor dem ersten Anstecken messen**. Der Lader ETA6098 hat keinen Temperaturfühler, die Schutzschaltung der Zelle bleibt deshalb Pflicht. Den NTC einer 3-poligen Zelle nicht anschließen.
- **Ladestrom.** Das Board lädt mit 0,2 A (R35 = 820 kΩ). Für 600 mAh sind das rund 3,5 h bei 0,33 C, das passt; ein Tausch von R35 ist nicht nötig (H8).
- **Ladezustand.** Ein Ladezustandsmesser (MAX17048, 0x36 frei) ist nicht vorgesehen, die Spannungsmessung an GPIO4 genügt.

## 6. Laden und Dock

- **Gerät:** zwei Ladekontakte rechts an der Unterkante, Abstand 2,54 mm. Erste Wahl ist das magnetische 2-Pol-Paar von Hong Cheng; seine flache Zielseite sitzt im Gerät, die Federseite im Dock. Magnete und Verpolschutz stecken dann schon im Verbinder. Die Haltekraft ist nicht angegeben und wird an Mustern gemessen (H2). Reicht sie nicht, gilt der Rückfall:
  - im Gerät vergoldete Flächen (ENIG),
  - im Dock SMD-Federkontakte BWCD,
  - zwei Magnete Ø 3 × 2 mm wie in Rev H.
- **Dock:** Es steht quer wie ein Bilderrahmen, das Gerät lehnt rund 15° nach hinten, das Display zeigt zum Nutzer. Elektrik:
  - USB-C nur für Strom, 5,1 kΩ an CC1 und CC2,
  - Schutzschalter TPS25200 mit Strombegrenzung rund 0,5 A und Überspannungsabschaltung (schützt auch vor falschen Netzteilen),
  - TVS-Diode.

  Eigene kleine Platine (H5).
- **Im Dock** erkennt die Firmware VBUS an GPIO43 und schaltet in den Tischmodus: Tagesübersicht, häufigere Auffrischung, WLAN-Abgleich (S6).

## 7. Stückliste (Vorauswahl)

Bauteilrecherche vom 21.12.2026 bei JLCPCB/LCSC. Preis je Stück bei 1 Stück in USD. B = Basic-Teil, E = Extended (Rüstgebühr). Festgelegt wird die Stückliste im Schaltplan (H3).

| Funktion | Teil | LCSC | Art | Preis | Anmerkung |
|---|---|---|---|---|---|
| Taster HOCH, RUNTER, REC | E-Switch TL6340AF160Q, seitlich, 3,85 × 2,9 × 2,0, IP67 | C4944967 | E | 0,72 | bei LCSC nicht vorrätig, über DigiKey beistellen; sonst Alps SKSNLAE010 (C115363), Dichtung dann über Silikonkappe |
| Ein/Aus | Alps SSSS811101, Schiebeschalter seitlich, 6,7 × 2,6 × 1,4 | C109335 | E | 0,15 | schaltet nur das Signal PWR, nie den Akkupfad (höchstens 0,3 A) |
| Status-LED | Lite-On LTST-S270KRKT, rot, Seitenlicht | C125114 | E | 0,04 | rot, weil eine weiße LED an 3,3 V bei aktiv LOW kaum Spannung für den Vorwiderstand lässt; Lichtleiter Ø 2 bis 3 mm, gedruckt aus klarem Harz |
| Haptik-Treiber | TI DRV2605LDGSR | C527464 | E | 1,23 | I²C 0x5A |
| LRA | LEADER LD0832AA-0099F, Ø 8 × 3,2, 235 Hz | C2682305 | E | 1,16 | mit Litzen, von Hand löten |
| Stiftleiste | SHOU HAN PZ2.54-2x6PLT-L11.0, SMD, Träger 2,05 | C55213917 | E | 0,11 | niedrigster bestückbarer Träger |
| Schottky im Ladepfad | B5819W, 40 V, 1 A | C8598 | B | 0,02 | Durchlassspannung bei 0,2 A gegen den Eingangsbereich des ETA6098 prüfen (H3) |
| TVS | SMF5.0A | C193402 | E | 0,03 | Gerät und Dock |
| Ladekontakte | Hong Cheng HC-CX-FH254-1x2PZ-4040B (Gerät) und HC-CX-PH254-1x2PZ-4050B (Dock) | C56314394, C56314266 | E | 0,71 / 0,86 | Muster bestellen, Haltekraft messen; Paarung nur aus der Benennung abgeleitet |
| Federkontakte Dock (Rückfall) | BAT WIRELESS BWCD-L5.0W2.0H2.5 | C2826549 | E | 0,08 | 1,5 A, 10 000 Zyklen |
| Dock: USB-C | TYPE-C-31-M-12 | C165948 | E | 0,19 | |
| Dock: CC-Widerstände | 5,1 kΩ 0603 | C23186 | B | 0,002 | zwei Stück |
| Dock: Schutzschalter | TI TPS25200DRVR | C128401 | E | 1,09 | ILIM auf rund 0,5 A |
| Akku | Zelle 602535, 3,7 V, 600 mAh, mit Schutzchip | – | – | – | z. B. Ampul (EU); für D: Eremit 653040 (800 mAh) oder 803040 (1000 mAh) |

## 8. Folgen für die Software

| Kennung | Änderung |
|---|---|
| S2 | Drehung 90° bzw. 270° für das Querformat (Oberfläche bleibt 200 × 200), Einschalter `schieber` als Standard mit Zusatzplatine, Erkennung der Zusatzplatine über die Antwort des DRV2605L auf 0x5A |
| S3 | GPIO44 als LED (aktiv LOW), GPIO43 als VBUS-Eingang, Haptik über DRV2605L. Ohne Zusatzplatine: keine Haptik, LED-Ausgabe auf GPIO44 schadet nicht |
| S6 | Deep-Sleep: GPIO44 HIGH halten (LED aus), Wecken über GPIO1 bis 3 und GPIO18, Tischmodus bei VBUS |

Die Hardware-Regeln in `CLAUDE.md` (Motor-Gate an GPIO44, LED an GPIO43, Gate-Pulldown) gelten für die heutige Firmware und das Board ohne Zusatzplatine weiter. Sie werden mit S3 geändert.

## 9. Offene Prüfungen

Am echten Board (H2):
- J1: Pin 1, Zuordnung von SDA und SCL an Pin 8 und 10, Lage und Höhe der Buchse. Das STEP nennt das Teil `HEADER-SMD-F-2_54-2X5P-H8_5` (2 × 5, 8,5 mm hoch), der Hüllquader ist aber 15,7 mm lang (passt zu 2 × 6) und 9,0 mm hoch; der Schaltplan zeigt 2 × 6.
- Pads für die zwei Litzen: Signalseite des PWR-Tasters, VBUS (C33 oder ein USB-C-Pin).
- PWR-Knoten: Schaltet Dauer-LOW über den Schieber das Board ein und hält es (Annahme aus Rev H und Messung aus F0)?
- Höhe von BOOT, PWR, microSD und L1 unter der Zelle; Dicke des Displays (Modell: S/W rund 0,5 mm flacher als G).
- Akkustecker J6: Typ und Polarität.
- BOOT durch ein Nadelloch: Weg vom Gehäuserand zum Taster (rund 2,3 mm).

An Mustern (vor H6):
- Zelle 602535: Maße mit Schutzschaltung und Kabelabgang.
- Magnetverbinder: Haltekraft, Paarung.
- Schieber und Taster: Überstand der Betätiger über den Platinenrand.

## 10. Dateien

| Pfad | Inhalt |
|---|---|
| `cad/step_teile.py` | listet die Körper eines STEP-Modells mit Hüllquader; Quelle der Maße in Abschnitt 2 |
| `cad/bauraum.py` | Bauraumstudie mit Kollisionsprüfung; `--export` schreibt STEP nach `cad/out/` (nicht im Repository) und die Bilder nach `bilder/` |
| `bilder/bauraum_platte.png`, `bilder/bauraum_deck.png` | Vorderansicht und Schnitt der Varianten P und D |

Aufruf mit Python und CadQuery (zum Beispiel in einer eigenen Umgebung: `python -m venv`, dann `pip install cadquery matplotlib`):

```
cd hardware/rev-j/cad
python bauraum.py            # Bericht, Exit-Code 1 bei Kollision
python bauraum.py --export   # zusätzlich STEP und PNG
```
