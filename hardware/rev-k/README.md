# Cerebro Hardware Rev K: Konzept

Stand 21.12.2026, **Entwurf bis zur Wahl der Anordnung**. Nichts davon ist gebaut, bestellt oder nachgemessen.

Belegart: **[D]** Datenblatt oder Schaltplan, **[S]** STEP-Modell oder Zeichnung, **[H]** Händlerangabe, **[R]** gerechnet, **[A]** angenommen, **[M]** am Board gemessen.

Basis bleibt das vorhandene Waveshare ESP32-S3-ePaper-1.54G. Neu ist das Display **Good Display GDEY029T94** (2,9 Zoll, 296 × 128, Schwarz/Weiß, SSD1680), quer genutzt. Dazu kommen eine Zusatzplatine, ein größerer Akku und ein Dock.

## 1. Passt das Display an die Platine?

**Urteil: passt laut Unterlagen direkt, ohne Änderung an der Platine.** Endgültig ist das erst nach den Messungen in Abschnitt 8.

| Punkt | Hauptplatine | GDEY029T94 | Ergebnis |
|---|---|---|---|
| Buchse J10 | 24-polig, 0,5 mm [D] | 24-polig, 0,5 mm, 12,5 mm breit, 0,3 mm dick [D S. 7] | passt |
| Belegung | Signale und Versorgung an denselben Pins | – | keine Vertauschung. Zusätzliche Kondensatoren an Pin 4 (NC) und 19 (VPP) stören nicht. VPP nie extern beschalten |
| Kontaktseite | Buchse vermutlich mit Unterkontakt [A] | Kontakte auf der Bildseite, nach dem Falten zur Platine [S] | wie beim alten Panel, am Teil prüfen |
| Schnittstelle | BS über 0 Ω an GND [D] | BS1 LOW = 4-Leiter-SPI [D S. 9] | passt. Schreiben bis 20 MHz, Lesen höchstens 2,5 MHz |
| Pegel | EPD3V3, höchstens 3,31 V [D] | 2,2 bis 3,7 V [D S. 10] | passt |
| Panel-Versorgung | GPIO6 LOW = an [M] | – | bleibt |
| BUSY | GPIO8 | **HIGH = beschäftigt** [D S. 9] | umgekehrt zum heutigen Panel, Firmware anpassen |
| Ladungspumpe | RESE 3 Ω, BSS138, Spule ohne Wertangabe [D] | 2,2 Ω, Si1308, 47 µH [D S. 29] | gleiche Schaltung, schwächer ausgelegt. Das alte Panel verlangt dieselbe Schaltung und läuft. VGH und VGL beim ersten Refresh messen, nicht vorsorglich umlöten |
| Refresh | – | voll 3 s, schnell 1,5 s, Teil 0,3 s; nach 5 schnellen oder Teil-Refreshs ein voller [D S. 10] | – |
| Temperatur | Firmware sperrt außerhalb 0 bis 40 °C | 0 bis 50 °C [D S. 9] | Grenze bleibt bei 40 °C |

**Gesperrte Befehle (OTP):** 0x08, 0x2A, 0x30, 0x36, 0x39. OTP lässt sich auch mit intern erzeugter Spannung schreiben. Der Treiber sendet deshalb nur Befehle aus einer Positivliste.

**Altes Panel lösen:** USB und Akku ab. Das Panel liegt auf 2,5 mm Schaum über der Buchse [S]. An der Lautsprecherseite anheben, nicht an der Flexleitung. Schaum mit dünnem Kunststoffwerkzeug lösen, Verschluss der Buchse öffnen, Leitung gerade herausziehen. Vorher fotografieren, welche Seite zur Platine zeigt.

**Erst neue Firmware, dann Panel anstecken.** Die heutige Firmware wählt ohne Eintrag den Treiber des alten Panels.

Schaltplan- und Maßdatei des 1.54G sind bytegleich mit denen des S/W-Boards (SHA-256 in `../basis-board/README.md`). Die Bestückung des vorhandenen Boards ist damit nicht belegt.

## 2. Bauraum und Varianten

Das Panel ist 79 × 36,7 mm groß, die Hauptplatine 47,8 × 34 mm. Seine 14,4 mm lange Flexleitung legt die Lage fest: USB-C links, rechts steht das Panel 36 mm über. Dahinter liegt der Akku.

Rechenmodell: `cad/bauraum.py` mit Kollisionsprüfung, Wänden (vorn 1,4, hinten 1,6, seitlich 2,0 mm) und 10 % Quellreserve für die Zelle.

| Variante | Breite × Höhe × Dicke (mm) | Volumen | Akku | Laufzeit im Alltag [R] | Montage | Risiko | Urteil |
|---|---|---|---|---|---|---|---|
| **A: Akku neben der Platine, Zusatzplatine auf J1 gesteckt** | **89,4 × 41,3 × 19,2** | 71 cm³ | **1050 mAh** [D] | rund 10 Tage | stecken, zwei Litzen | gering | **empfohlen** |
| B: wie A, Kunststoffträger der Stiftleiste entfernt | 89,4 × 41,3 × 17,8 | 66 cm³ | 1050 mAh [D] | rund 10 Tage | 12 Stifte frei einlöten, Träger abziehen | mittel: Stifte müssen ohne Träger fluchten; über J1 ist kein Platz für Taster, alle drei rücken nach rechts | nur wenn 1,4 mm zählen |
| C: J1 ausgelötet, Zusatzplatine flach aufgelötet | 89,4 × 41,3 × **14,4** | 53 cm³ | 900 mAh [H] | rund 8 bis 9 Tage | Heißluft am Board, REC auf eigener kleiner Platine | hoch: Platine kann Schaden nehmen, kaum rückgängig zu machen; Akkumaß nur geschätzt | Option für das flachste Gerät |
| D: Akku hinter der Platine (wie Rev J) | 87,8 × 41,3 × 19,2 | 70 cm³ | 500 mAh | – | – | – | verworfen: halber Akku bei gleicher Größe, reale Zelle kollidiert |
| E: flacher Akku hinter allem | 87,8 × 41,3 × 27,6 | 100 cm³ | 2100 mAh [D] | – | – | – | verworfen: 8 mm dicker, Akku liegt über der Antenne |

Laufzeit gerechnet mit 30 min Aufnahme und 5 min WLAN am Tag, 80 % nutzbarer Kapazität und der Einschaltlösung aus Abschnitt 4. Ohne Messung.

![Variante A](bilder/bauraum_a_stecken.png)

Bilder: [B](bilder/bauraum_b_ohne_traeger.png), [C](bilder/bauraum_c_flach.png).

**Warum A.** Die Platine bleibt unverändert und lässt sich jederzeit abziehen. Der Akku fasst den größeren der beiden realistischen Werte. Der Preis sind 4,8 mm mehr Dicke als bei C. Handgeräte liegen bis rund 16 mm Dicke gut in der Hand [A]; das erreicht nur C.

**Was allen Varianten gemeinsam ist**
- Sichtbare Fläche 66,9 × 29,1 mm. Links bleibt ein breiterer Rand (rund 16 mm), rechts rund 7 mm: Das Bild sitzt nicht mittig.
- Das Panel liegt vor der Antenne. Vor dem Gehäuse den Empfang mit und ohne Panel und Akku messen.
- Eine Verlängerung der Flexleitung würde rund 5 mm Breite sparen, bringt aber eine zusätzliche Steckstelle an der Ladungspumpe. Nicht verfolgt.

### Zellen

Die Typnummer nennt nur die nackte Zelle. Mit Schutzplatine kommen bis zu 2,5 mm Länge, 1 mm Breite und 0,5 mm Dicke dazu [D].

| Für | Zelle | Maß mit Schutzplatine | mAh | Preis, Stand 21.12.2026 |
|---|---|---|---|---|
| A, B | Akyga LP103035 (AKY0662) | höchstens 37,5 × 31 × 10,5 mm [D] | 1050 [D] | rund 25,72 PLN (Kamami, nicht bestätigt); Ropla 123 Stück, ab 2 |
| A, B Ersatz | Ampul 102535 | 37,5 × 26 × 10,5 mm [A] | 1000 [H] | 7,61 € |
| C | Ampul 803035 | 37,5 × 31 × 8,5 mm [A] | 900 [H] | 8,54 € |

Der Stecker der Zellen passt nicht auf J6. Fertiges Kabel: Molex PicoBlade 2181120200 (DigiKey, 2,23 €). Vorher J6 ansehen: Waveshare nennt an einer Stelle MX1.25, an anderer GH1.25.

**Akkusicherheit:** nur Zellen mit Schutzschaltung. Polarität vor dem ersten Anstecken messen (J6 Pin 1 = VBAT, Pin 2 = GND). Bei Lötarbeiten Akku abziehen. Der Lader hat keinen Temperaturfühler: nicht unter 0 °C und nicht über 45 °C laden. Der Ladestrom bleibt bei 0,2 A (rund 6 h für 1050 mAh [R]).

## 3. Bedienung (Variante A)

Oberkante von links: HOCH, RUNTER, Antennenlücke, REC mit LED. Ein/Aus links oben. Unterkante frei bis auf microSD und zwei Nadellöcher für die Board-Taster PWR und BOOT.

| Bedienteil | Taster | Kraft, Hub [D] | Kappe | Erkennung |
|---|---|---|---|---|
| REC | Panasonic EVQ-P7A01P | 2,2 N, 0,2 mm | 15 × 5 mm, Schutzrand 0,8 mm höher | groß, Mulde mit Querrillen |
| HOCH | EVQ-P7J01P | 1,6 N, 0,2 mm | 10 × 4 mm, Überstand 0,6 mm | ein Punkt |
| RUNTER | EVQ-P7J01P | 1,6 N, 0,2 mm | 10 × 4 mm, Überstand 0,6 mm | glatt |
| Ein/Aus | Schieber Alps SSSS811101 | 1,5 N, 1,5 mm | 0,5 bis 1 mm versenkt | nur mit Fingernagel |

- Abstand HOCH zu RUNTER 14 mm: Vorzugswert für Handgeräte nach MIL-STD-1472H, 5.19.3. Ein Steg liegt dazwischen. REC liegt 33 mm weiter rechts unter dem Zeigefinger der rechten Hand.
- Die 1,35 mm flachen Taster passen als einzige geprüfte über J1. Kappenmaße sind Vorschlag [A], Prüfung am gedruckten Muster.
- **Motor:** Vybronics VLV041235L, 12 × 4 × 3,5 mm, rechts oben neben dem Akku direkt am Gehäuse, rund 70 mm vom Mikrofon entfernt [R].
- **Dock:** Druck von oben kippt das Gerät nicht, wenn die hinteren Füße 45 mm hinter der vorderen Unterkante stehen [R].
- **Offen:** Ein kurzer REC-Druck aus dem Ruhezustand ist vorbei, bevor die Firmware läuft (rund 0,56 s). Vorschlag: Aufnahme startet, wenn REC dann noch gedrückt ist, mit kurzer Vibration davor.

## 4. Zusatzplatine

```
J1  1 GPIO1  ── HOCH gegen GND
J1  3 GPIO2  ── RUNTER gegen GND ◀── Weckimpuls beim Einlegen ins Dock (AO3400A, 100 nF, 1 MΩ an VBUS)
J1  5 GPIO3  ── REC gegen GND
J1 12 GPIO44 ── LED rot nach 3V3, 330 Ω, aktiv LOW, 100 kΩ Pull-up
J1 11 GPIO43 ◀─ Teiler 100 kΩ / 180 kΩ ◀─ VBUS, dazu 10 kΩ von VBUS nach GND
J1  8 SCL, 10 SDA ── DRV2605L (0x5A) ── LRA
J1  4 3V3, 6 GND ── Versorgung
J1  2 VSYS, 7/9 USB D−/D+  nicht angeschlossen
Litze Key2 Pin 2 ◀── Schieber gegen GND (EIN = geschlossen)
Litze VBUS (C33) ◀── MAX40200 ◀── 4,7 µF, 10 kΩ nach GND, TVS ◀── Ladekontakt +
```

| Punkt | Festlegung | Grund |
|---|---|---|
| Schieber | an **Key2 Pin 2**, nicht am Netz GPIO18 | dazwischen liegt D8; an GPIO18 schaltet das Board im Akkubetrieb nicht ein [D] |
| Ruhestrom | GPIO17 wach HIGH, **im Deep-Sleep LOW** | hält der Schieber, ist GPIO17 im Schlaf unnötig und kostet nur rund 2,6 mA [R]. Zusatzstrom dann 0,38 statt 3,3 mA. **Ändert eine Regel in `CLAUDE.md`, braucht Traums OK** |
| GPIO42, GPIO6 | im Schlaf HIGH oder hochohmig | auf LOW je 0,33 mA [R] |
| Teiler | 100 kΩ / 180 kΩ plus 10 kΩ Ableitung | 100 kΩ / 100 kΩ aus Rev J erreicht den HIGH-Pegel nicht sicher |
| Diode | MAX40200 statt Schottky | mit Schottky blieben bei 4,75 V am Kontakt nur 4,41 V, der Lader startet erst bei 4,5 V. LM66100 (0,33 €) ist die günstigere Alternative, lässt die Kontakte beim Abnehmen mit gestecktem USB aber unter 5 V |
| Wecken | VBUS-Impuls auf GPIO2 | GPIO43 kann nicht wecken. Die Firmware verwirft RUNTER, wenn gleichzeitig VBUS erscheint |
| Regeln aus `CLAUDE.md` | Motor nie während einer Aufnahme, LED bei jeder Aufnahme an | setzt die Firmware durch. LED an GPIO44 flackert beim Start nicht (Issue #7) |
| I²C | keine Pull-ups | das Board hat 4,7 kΩ |

**Vor dem Anstecken** muss die Firmware auf diese Belegung umgestellt sein. Die heutige hält GPIO44 LOW (LED dauernd an) und treibt GPIO43 gegen den Teiler.

## 5. Dock

- **2-polig laden, kein USB über das Dock.** Vier Pole brächten Flashen im Dock, legen aber zwei USB-Buchsen parallel auf dieselben Datenleitungen und führen bei offenem Kontakt Spannung. Geflasht wird über USB-C.
- **Kontakte:** Im Dock drei Federstifte Mill-Max 0907 (Plus, GND, Erkennung), im Gerät drei flache Gegenstücke Mill-Max 1944 in der Rückwand unten, Raster 4,5 mm. Erst wenn das Gerät liegt, schaltet das Dock die Spannung ein.
- **Magnete:** zwei Paare 5 × 2 mm N52, gegensinnig gepolt, höchstens 1,6 mm Abstand. Falsch herum liegen Kontakte und Magnete oben: kein Halt, kein Strom. Mindestens 15 mm Abstand zu Lautsprecher und Motor, 10 mm zur Antenne [A].
- **Dock-Platine:** USB-C nur für Strom (je 5,1 kΩ an CC1 und CC2), TPS25200 mit R_ILIM 169 kΩ (504 / 573 / 648 mA [R]), TVS.
- **Dock und USB-Kabel gleichzeitig** darf nicht gehen, sonst speist das Dock rückwärts in den PC. Die linke Dockwange verdeckt die USB-C-Öffnung.
- **Nie an J1 Pin 2 (VSYS) laden:** Der Strom ginge ungeregelt in den Akku.

## 6. Stückliste (Vorauswahl)

Preise netto für 1 Stück, falls nicht anders genannt, Abruf 21.12.2026, ohne Versand und Bestückung. Nichts ist bestellt.

| Ort | Teil | Bezug | Preis |
|---|---|---|---|
| Zusatz | Panasonic EVQ-P7A01P (REC), 2 × EVQ-P7J01P | DigiKey | 0,26 € (P7A01P) |
| Zusatz | Alps SSSS811101 | DigiKey, LCSC C109335 | 1,22 € / 0,15 $ |
| Zusatz | Stiftleiste Samtec TLW-106-05-G-D | DigiKey | 2,80 € |
| Zusatz | TI DRV2605LDGSR | DigiKey, LCSC C527464 | 2,22 € / 1,24 $ |
| Zusatz | LRA Vybronics VLV041235L | DigiKey | 3,58 € |
| Zusatz | LED Lite-On LTST-S270KRKT | LCSC C125114 | 0,04 $ |
| Zusatz | MAX40200AUK+T | DigiKey | 1,06 € |
| Zusatz | SMF5.0A, AO3400A | LCSC C193402, C20917 | 0,03 $, 0,08 $ |
| Zusatz | 3 × Mill-Max 1944-0-00-15-00-00-03-0 | DigiKey | 0,22 £ |
| Dock | TPS25200DRVR | LCSC C128401 | 1,11 $ |
| Dock | USB-C TYPE-C-31-M-12 | LCSC C165948 | 0,19 $ |
| Dock | 3 × Mill-Max 0907-0-15-20-75-14-11-0 | DigiKey | 1,02 € |
| beide | 4 × Magnet S-05-02-N52N | supermagnete | 0,31 € (ab 10) |
| Akku | siehe Abschnitt 2 | | |

## 7. Offene Punkte für das Layout

- Mill-Max 1944 ist 3,05 mm hoch, zwischen Zusatzplatine und Außenfläche sind nur 1,9 mm. Lösung im Layout: Kontakte auf einer tiefer sitzenden kleinen Platine oder ein flacheres Teil.
- Die Magnete sind 2 mm dick, die Rückwand 1,6 mm. Die Zusatzplatine bekommt dort Aussparungen, im Modell ist das noch nicht enthalten.
- Die Lötstifte der Stiftleiste ragen 0,8 mm heraus, die Rückwand bekommt dort eine Tasche (Restwand 1,0 mm).
- Typ und Maße des Lautsprechers sind nirgends dokumentiert. Im Modell steht ein Platzhalter von 15 × 11 × 3,5 mm.

## 8. Messliste vor dem Layout

Stromlos, Akku ab:
1. J1: Pin 6 gegen GND, Pin 4 gegen 3V3, Pin 2 gegen VSYS. Daraus folgt die Lage von Pin 1.
2. J1: Höhe über der Platine (Soll 9,0 mm, der Teilename sagt 8,5) und Einstecktiefe.
3. R55 (Soll 3 Ω), Aufdruck der Spule L9, Typ des Steckers J6.
4. Key2 Pin 2 und GPIO18: kein direkter Durchgang, nur über die Diode.
5. Höhe der Board-Taster, von microSD und L1.
6. Neues Panel neben das alte legen: Pin 1, Kontaktseite, Breite, Dicke.
7. Lautsprecher: Länge, Breite, Dicke, Kabel.

Mit Strom:

8. Ruhestrom mit Schieber (Drahtbrücke an Key2 Pin 2), GPIO17 HIGH und LOW, mit gesteckter microSD.
9. Beim ersten vollen Refresh VGH und VGL messen.
10. WLAN-Empfang mit und ohne Panel und Akku.

## 9. Dateien

| Pfad | Inhalt |
|---|---|
| `cad/bauraum.py` | Bauraumstudie. Exit-Code 1 bei Kollision in einer nicht verworfenen Variante. `--export` schreibt STEP nach `cad/out/` (nicht im Repository) und die Bilder |
| `bilder/` | Vorderansicht und Schnitt der Varianten A bis C |

```
python -m venv .venv && .venv/Scripts/pip install cadquery matplotlib
.venv/Scripts/python hardware/rev-k/cad/bauraum.py
```
