# Cerebro: Gesamtdokumentation (Stand Rev H, 12.12.2026)

Fasst Entscheidungen, Gehäuse Rev A bis H und die Datei-Liste zusammen. Es gilt der Stand Rev H; überholte Maße früherer Revisionen stehen nur im Revisionsverlauf.

## 1. Entscheidungen und offene Punkte

Entschieden:
- Hardware: Waveshare ESP32-S3-ePaper-1.54G, Variante mit Akku. Datenpaket Rev 1.1.
- Software: Rust auf esp-idf-svc (std), C-Komponenten per FFI. Auswertung auf Handy und PC, keine Cloud; Companion als App und Web.
- Bedienung: drei Tasten, Vibrationsmotor, rastender Ein/Aus-Schieber, der den PWR-Taster hält (GPIO18 meldet den Schieber, GPIO17 hält die Versorgung).
- Zugänge: Lichtleiter zur LED; kein microSD-Schlitz, kein BOOT-Loch.
- Ladestation: Dock mit Pogo-Pins. Gehäuse so staub- und spritzwasserdicht wie möglich, J1 ausgelötet, Schalter direkt an die J1-Pads.
- Fertigung: erst 3D-Druck-Passprobe, dann CNC-Aluminium; erster CNC-Prototyp höchstens 140 Euro.
- Display: für beide Varianten planen (G-Farbpanel und Schwarz/Weiß); Wahl steht aus (Teil-Refresh des G-Panels nicht belegt, Test im Firmware-Spike).
- Gestaltung: Haltung von Teenage Engineering, keine Kopie. Favorit V6 (einfarbig Grau, Akzent Orange), große Tasten, Vibrationsmotor. Anzeige am Band wird kopfüber gelesen.
- Trageband: eine Öse unten links, Halskordel nach Arktis-Vorbild (Rev H).

Offen: Funktionsliste und MVP, Display-Wahl, Aufnahme-Anzeige, Aufnahmeformat, Transkriptionssprachen, App-Form (Modul in der Flutter-App TRAUM oder eigene App), CAD-Programm, Netzteil fürs Dock, Board vermessen.

## 2. Gehäuse: Aufbau (Rev H)

- Zwei Druckteile: Frontschale und Rückdeckel, Stufenfuge (Zunge) bei D 11,2. Außen 40,0 × 54,2 × 17,4 mm, Ecken R4,2. Wand 2,4; Frontwand 1,6; Rückwand 2,0. Innentiefe bis D 13,6. Innenmaß Xf −0,3 bis 34,9 (rechts Taster-Spitze 34,55), Yf −0,3 bis 49,1; PCB-Spiel 0,3.
- Kantenverrundung: Vorder- und Rückkante 0,8; Teilungsfuge 0,4 je Seite.
- PCB: 4 blinde Bosse in der Frontschale (Pilotloch Ø1,7), Rückdeckel mit 4 Schraubdomen. Schrauben M2 × 14 ISO 7380 Edelstahl mit Unterlegring von hinten; O-Ring-Scheibe in Senkung Ø5,0 × 1,2. Dome pressen die Platine.
- Sichtfenster 27,8 × 27,8, Mitte Xf 17,0 / Yf 26,2, Außenfase 0,9. Fensterscheibe 0,5 mm Klarsicht in Tasche 30,4 × 30,4 × 0,6, von innen verklebt. Frontwand 0,2 Luft zur Displayfront.
- USB-C 9,8 × 4,0 (R1,6), Senkung 12,5 × 7,0 × 1,2 für Silikon- oder TPU-Stopfen.
- Dichtung Stirnfuge: Nut 1,0 × 0,8 im Rückdeckel für Silikon-Rundschnur Ø1,0 (ca. 170 mm).
- Lautsprecher: Gitter oben 38 × Ø1,0 (Raster 1,5 versetzt), Akustikvlies-Tasche 13 × 7,4 × 0,6 innen. Mikrofon-Öffnungen unten Ø1,5 bei Xf 7,7 (D 3,3 und 5,7) mit Membrantaschen Ø4,0 × 0,5 (ePTFE). O1, S1 (SHTC3) und U3 (Xf 25,8, D 5,7) sind nicht geöffnet.
- Schutzgrad: Staub und Spritzwasser, nicht dauerhaft untertauchbar (USB-C-Buchse der Platine nicht dicht).
- Rücken: Antennenfeld-Vertiefung 6 × 6 × 0,4 oben links (bei Metall Kunststoffeinsatz). Zierraster 9 × 3, Ø0,9, 0,5 tief, blind.
- Material: PA12 SLS für Prototypen (funkdurchlässig). Masse bei 11,8 cm³: PA12 ca. 12 g, Magnesium AZ31 ca. 21 g, Alu 6061 ca. 32 g. Alu und Magnesium brauchen ein Antennenfenster; Magnesium: Späne brennbar, Beschichtung Pflicht, Guss nur für Serie.
- Varianten im Viewer: V1 Hellgrau/Dunkelgrau/Orange, V2 Schwarz/Graphit/Rot, V3 Off-White/Schwarz/Gelb, V4 Dunkelblau/Graphit/Orange, V5 bunte Tasten, V6 einfarbig Grau/Orange (Favorit).

## 3. Bedienelemente

- Links HOCH Yf 29,4 und RUNTER Yf 18,9 (Mitte 24,15; Grenze oben MX1.25-Stecker ab Yf 31,6). Köpfe 9,0 × 7,0 (R2,0), 1,6 erhaben, Pfeile 0,5 tief graviert, Kappenmitte D 6,9. Bohrung Ø3,0, Stößel Ø2,6 mit O-Ring 1,8 × 0,6, Stößelachse D 7,5. Taster an den ehemaligen J1-Pads.
- Rechts REC Yf 26,0: Stadion 14 × 7, 1,6 erhaben, 9 Rillen, Stößelachse D 7,95, eigener Seitentaster auf dem TF-Halter (Xf 32,0 bis 34,4), GPIO3. Grenze unten: BOOT-Taster bis Yf 22,3. Alternative REC auf BOOT (GPIO0): Download-Modus beim Einschalten, nicht gewählt.
- Ein/Aus-Schieber rechts Yf 9,5, D 6,15, Schlitz 8 × 3 mit TPU-Manschette. Knopf 5,0 × 5,5 mit 3 Rillen, Stellung EIN drückt PWR (bewusste Überlappung 0,19 mm³).
- LED-Lichtleiter Ø1,7 bei Xf 27,5 / Yf 46,0 (bis D 2,2 eingeklebt, LED 0603 am Ende).
- Front-Tasten unter dem Display gehen nicht: dort liegt das Panel hinter der Frontwand.

## 4. Innenleben und Verdrahtung

Bestellteile:
| Teil | Typ | Daten | DigiKey |
|---|---|---|---|
| Seitentaster (3x, besser 5x) | E-Switch TL6340AF160Q | IP67, seitlich, 160 gf, 2,90 × 3,85 × 2,00, 200.000 Zyklen | 141-TL6340AF160QCT-ND |
| Ersatztaster | Panasonic EVQ-P7L01P | seitlich, 160 gf | P16769CT-ND |
| Vibrationsmotor | Vybronics VC0825B002F | ERM Ø8, 3 V, Litzen (LRA nur mit DRV2605L, I²C 0x5A) | 1670-VC0825B002F-ND |
| MOSFET | AO3400A SOT-23 | N-Kanal Logic-Level | |
| Diode | 1N4148W | Freilauf am Motor | |
| R, C | 100 Ω (Gate, LED), 4,7 kΩ (Pulldown), 100 nF (Motor) | 0603/0805 | |
| LED | 0603 weiß | hinter Lichtleiter | |
| Litze | Kynar AWG30 (Signal), AWG28 (3V3/GND) | | |
| Sonstiges | Klebeband 0,3 mm, Kapton, 2K-Epoxid, UV-Kleber, O-Ringe 1,8 × 0,6 | | |

Taster-Maße aus Distributor-Daten, Datenblatt vor dem Druck prüfen.

Befestigung:
- Taster HOCH/RUNTER auf gedruckten Tasterböcken (Xf 0,2 bis 3,6, 4,2 lang, 2,0 hoch, Kanal 2,2 × 1,4 über Padspalte Xf 2,83), mit Epoxid auf die Platinenrückseite. REC-Bock 0,6 mm auf dem TF-Halter.
- Akku: 4 Eckwinkel im Rückdeckel (0,8 × 3,0, 1,5 hoch, 0,3 Luft) plus Klebeband. Maximal 20,7 × 34 × 6,0 mm (22 mm Breite nur bei höchstens 5,4 mm Dicke). Maße am Board prüfen.
- Motor: Klebepad im Zentrierring des Rückdeckels (Ø8,4 innen, Xf 4,8 / Yf 22,2, D 10,9 bis 13,6).
- Treiber (AO3400A, Diode, 2 R in Schrumpfschlauch) und Schottky in Ringen im Rückdeckel.
- Frontschale: Kabelarm links unter J1 (Yf 13,5 bis 14,5, 4 Schlitze, D 9,4), 2 Kabelkämme rechte Wand (Yf 12,0 und 19,5, D 9,9), Kamm oben für das LED-Paar (Xf 26,6 bis 29,0), Hülse für Lichtleiter und LED. Schlitze nach hinten offen, der Deckel hält die Leitungen.

Verdrahtung (Annahme Pin 1 von J1 bei Xf 2,83 / Yf 28,72, am Board prüfen):
- GPIO1 (Pin 1) HOCH, GPIO2 (Pin 3) RUNTER, GPIO3 (Pin 5) REC, Gegenkontakt GND (Pin 6). Aktiv LOW, interne Pull-ups. Taster immer GPIO gegen GND, nie quer über eine Pinreihe (GPIO1 gegen VSYS wäre ein Kurzschluss). GND per Litze von Pin 6 verteilen.
- Motor: + an 3V3 (Pin 4), − an Drain; Source an GND; Gate über 100 Ω an GPIO44 (Pin 12), 4,7 kΩ Gate nach Source; 1N4148W und 100 nF parallel zum Motor.
  Warum 4,7 kΩ (bis 12.12.2026: 100 kΩ): Nach jedem Reset liegt GPIO44 bis zum Start der Firmware auf dem internen Pull-up des ESP32-S3 (typisch 45 kΩ). Mit 100 kΩ ergab das etwa 2,3 V am Gate, über der Schwellspannung des AO3400A (min. 0,65 V), der Motor konnte also bis zum Firmware-Start mitlaufen (laut F0-Log rund 0,56 s nach dem Reset, siehe Spezifikation Abschnitt 4). Mit 4,7 kΩ bleibt das Gate bei etwa 0,31 V; unter 0,65 V bleibt es, solange der Pull-up nicht unter etwa 19 kΩ liegt. Treibt GPIO44 HIGH, liegen am Gate etwa 3,2 V bei 0,7 mA Querstrom. Im Deep-Sleep muss die Firmware GPIO44 LOW und ohne Pull-up halten; ein aktiver Pull-up kostet sonst rund 66 µA.
- LED: 3V3, 100 Ω, Anode; Kathode an GPIO43 (Pin 11), leuchtet bei LOW.
- Pins 7 und 9 (USB D−/D+) nicht berühren. Vor dem ersten Akku-Einstecken auf Kurzschluss zu VSYS/3V3 messen; Akku-Polarität prüfen (rot = VBAT = J6 Pin 1).
- GPIO-Belegung: GPIO1 Hoch, GPIO2 Runter, GPIO3 REC (teilt sich mit der grünen Onboard-LED), GPIO43 LED, GPIO44 Vibration, GPIO18 Schieber/PWR, GPIO17 Power-Hold.
- Kabelwege: links neben J1 nach unten, Kanal unten (Yf 4 bis 7, D 8 bis 12) unter dem Akku, rechts hoch (Xf 32 bis 34, D 9 bis 11) zu REC. LED-Paar: seit Rev H durch die Gasse Xf 8,6 bis 9,2 neben dem Akku und über den Akku (Yf 42) zur Oberkante (Yf 48,6), damit nichts über der Antennenzone läuft.

## 5. Laden (Rev G und H)

- Gerät: 2 flache Zielkontakte Mill-Max 3024-0-01-15-00-00-03-0 (Lötkelch bis AWG22, Einpressen in 1,422 mm; Alternative 1954-0-00-15-00-00-03-0) in der Unterwand der Frontschale vor der Fuge, Xf 17,02 ± 8,89 (MINUS links 8,13, PLUS rechts 25,91), D 8,6, mit Epoxid-Kragen. Kopfmaße unbestätigt, modelliert Ø2,6 × 0,4. Rückseite ohne Kontakte. Laden per USB-C-Kabel bleibt möglich.
- Magnete: 4 × NdFeB Ø3 × 2 im Boden des Rückdeckels (Xf 8,1 / 11,3 / 22,7 / 25,9, D 13,2), gegenpolig zum Dock (Andocken nur in einer Richtung).
- Verdrahtung Gerät: Kontakt + über Schottky B5819W (Anode) an VBUS hinter der USB-C-Buchse [Lötpunkt am Board suchen, ca. 21,6 / 7,5 / 4,65]; Kontakt − an das USB-C-Blechgehäuse (GND, mit Durchgangsprüfer bestätigen). Die Diode hält die offenen Kontakte spannungsfrei, wenn ein USB-Kabel steckt. Ladestrom 0,2 A (ETA6098).
- Ladeschale: 45°-Keil, Gerät steht aufrecht, Display nach vorn oben; außen ca. 52,4 × 43 × 37 mm. Anschlagleiste am Fuß (Oberkante D 6,6, hält das Mikrofonloch frei), Pogo-Platte, Deckel mit Platinenschienen, Filz-Vertiefung, Zierrille, Prägetext CEREBRO, USB-C-Ausschnitt. Kantenverrundung Stirn 0,7, Backen 0,5, Deckel 1,0 und 0,5. Druckteile Dock und Dock-Deckel in Druckorientierung.
- Dock-Kontakte: 2 Federkontakte Mill-Max 0906-2-15-20-75-14-11-0 (Ø1,5, Länge 6,25, Hub max. 1,4, 60 g bei halbem Hub, 6,5 A), 0,5 mm Vorspannung.
- Dock-Elektrik: USB-C-Breakout mit 5,1 kΩ an CC1 und CC2, VBUS, PTC 0,5 A, Federkontakt +; GND an Federkontakt −.
- Grenzen: angedocktes Gerät verdeckt USB-C teilweise. Haltekraft: 4 Magnete geschätzt 0,35 kg bei 1,2 mm Spalt gegen etwa 0,07 bis 0,12 kg Federkraft, durch Test bestätigen (ggf. größere Magnete).

## 6. Öse und Kordel (Rev H)

- Feste Lasche an der linken Wand der Frontschale unten: Mitte Xf −7,7 / Yf 5,5, D 2,9 bis 6,1 (3,2 dick), Außenradius 4,0, Bohrung Ø4,4 in Tiefenrichtung. Rückdeckel ohne Kordelkanäle.
- Kaufteile: Karabiner (Federhaken ca. 25 × 11, Draht bis 2,4, Wirbelring Ø10), Rundkordel Ø4 mit Schieber und Endkappe (z. B. Handyketten-Set), Sollbruch-Verbinder (Breakaway) in der Halsschlinge.
- Hängewinkel: Das Gerät hängt etwa 53° aus der Kopfüber-Lage gedreht. Ein Aufhängepunkt diagonal vor der Ecke ergäbe etwa 37° (Dock-Kollision dann neu prüfen). Bei Aufhängung Anzeige per Software drehen.

## 7. Prüfungen und PCB-Anforderungen (Stand Rev H)

- Boolesche Kollisionsprüfung aller Teile, Kappen, Innenleben, Dock-Teile, Zubehör und 18 Leitungen: keine Überschneidung außer Schieber/PWR 0,19 mm³ (gewollt).
- Gegen Datenpaket Rev 1.1: FPC-Biegung (Xf 8,3 bis 23,3, Yf 3,48 bis 4,78, D 0 bis 2,6), Panel mit Unterbau, Lautsprecher-Bauraum (Xf 9,5 bis 24,5, Yf 42,4 bis 49,0, D 0,5 bis 9,0) und Antennenzone (Xf 0,5 bis 8,5, Yf 39,5 bis 43,1) frei von Gehäuse und Leitungen. USB-C mit 0,2 Luft frei.
- Ladekontakte außerhalb der USB-C-Buchse (Xf 11,25 bis 22,79), 1,6 mm über dem Mikrofonbauteil; U1 und U2 frei. Magnete 8,7 mm von der Leiterplatte, unter dem Akku.
- U1/U2: Mikrofon-Öffnung (Xf 6,4 bis 9,0) und zweifarbige Status-LED (rot Laden, grün GPIO3) vermutet.

## 8. Offene Punkte (am Board messen)

- Pin 1 von J1, Akku- und Lautsprechermaße (im Modell Platzhalter), Funktion U1 bis U3, Mill-Max-3024-Kopfmaße, VBUS-Lötpunkt, GND am USB-Schirm, Karabinermaße (Bohrung Ø4,4), Taster-Datenblatt TL6340.
- Kein BOOT-Zugang: Wiederherstellung nach Firmwarefehler nur, solange USB-Serial-JTAG aktiv bleibt; Lötpunkt an GPIO0 als Notausgang erwägen.
- Kein SHTC3-Luftloch: der Sensor misst die Innentemperatur.
- Magnet-Haltekraft testen; Dock-Netzteil wählen.

## 9. Revisionsverlauf

- Rev A: Passprobe 38,4 × 52,6 × 17,0, Wand 1,6, Sichtfenster, USB-C, Gitter, Platzhalter für Tasten.
- Rev B: abgedichtet, J1 entfernt, Außen 40,0 × 54,2 × 17,4, Dichtnut, Fensterscheibe, Stopfen, Membrantaschen.
- Rev C: kombiniertes Design aus fünf Bildrunden (REC rechts, HOCH/RUNTER links, Lichtleiter oben rechts, Farbsets V1 bis V5), Material-Vergleich.
- Rev D: V6, große Tasten, Vibrationsmotor, GPIO-Belegung.
- Rev E: Tastenlage mittig, Bestellteile, Befestigung, Verdrahtung, Explosionsansicht.
- Rev F: Ladeschale (liegend), Pogo-Kontakte im Rückdeckel, Halterungen, Kordel durch Eckkanal (36° schräg).
- Rev G: Kontakte an die Unterkante, Dock als 45°-Keil, Magnete Ø3 × 2, Kordelösen oben.
- Rev H: eine feste Öse unten links, Halskordel mit Karabiner, Verrundung der Kanten, LED-Leitungen aus der Antennenzone.
- Rev H, 12.12.2026: Gate-Pulldown -R2 von 100 kΩ auf 4,7 kΩ (Vishay RCA06034K70FKEA), Zeichnungen CRB-H-0000 und CRB-H-0001 Index B.

## 10. Dateien in diesem Paket

- 00_Cerebro_Gesamtdokumentation.md: diese Datei.
- 01_Druckteile_STL: 12 druckfertige Teile.
- 02_Alle_Bauteile_STL: alle Bauteile inklusive Innenleben und Zubehör.
- 03_STEP: Cerebro_RevH_Baugruppe_Dock.step.
- 04_Viewer: viewer_revH.html (3D-Ansicht mit Explosions- und Ladeposition), h_wiring.json.
- 05_Quellcode: gehaeuse_revB.py bis gehaeuse_revH.py, e_wiring.json, build_viewer_H.py, checkH.py, checkH_w2.py, checkH_req.py; Unterordner zeichnungen/ erzeugt den Zeichnungssatz.
- 06_Zeichnungen: normgerechter Zeichnungssatz (PDF, 20 Blätter) und STEP je Teil.
- Neu erzeugen: Python mit cadquery, Ordner out/ anlegen, gehaeuse_revE.py (schreibt e_wiring.json), dann gehaeuse_revH.py. Prüfung: checkH.py, checkH_w2.py, checkH_req.py. Viewer: build_viewer_H.py.
