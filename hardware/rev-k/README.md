# Cerebro Hardware Rev K: Konzept

Stand 22.12.2026. Gewählt ist Variante C (Abschnitt 2). Nichts davon ist gebaut, bestellt oder nachgemessen.

Belegart: **[D]** Datenblatt oder Schaltplan, **[S]** STEP-Modell oder Zeichnung, **[H]** Händlerangabe, **[R]** gerechnet, **[A]** angenommen, **[M]** am Board gemessen.

Basis bleibt das vorhandene Waveshare ESP32-S3-ePaper-1.54G. Neu ist das Display **Good Display GDEY029T94** (2,9 Zoll, 296 × 128, Schwarz/Weiß, SSD1680). Das Gerät wird **hochkant** genutzt. Dazu kommen eine Zusatzplatine, ein größerer Akku und ein Dock.

### Entscheidungen von Traum (21. und 22.12.2026)

| Punkt | Entscheidung |
|---|---|
| Lage | **hochkant**, nicht quer. Ersetzt das Querformat aus dem Auftrag und aus Rev J, auch im Dock |
| Anordnung | **Variante C**: Akku neben der Platine, J1 entfernt, Zusatzplatine mit Kabel verbunden, 14,4 mm dick |
| GPIO17 im Deep-Sleep | darf LOW, **nachdem** eine Messung am Board zeigt, dass der Schieber allein hält |
| Dock | nur laden, kein USB |
| REC im Ruhezustand | halten, bis das Gerät vibriert, dann läuft die Aufnahme |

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

Das Panel ist 36,7 × 79 mm groß, die Hauptplatine 34 × 47,8 mm. Die 14,4 mm lange Flexleitung legt die Lage fest: Die Hauptplatine sitzt oben, das Panel steht unten 36,6 mm über. Es sitzt 0,5 mm tiefer als das alte Panel, sonst reicht die Leitung nicht sicher auf die Kontakte von J10. Dahinter liegt der Akku.

**Warum USB-C nach oben zeigt:** Die Seite mit den Anschlüssen für die Tasten liegt dann rechts am Daumen, das Mikrofon oben und nicht in der Handfläche, die Antenne über der Hand, die Dock-Kontakte unten weit weg von Antenne und Lautsprecher.

Rechenmodell: `cad/bauraum.py` mit Kollisionsprüfung, Wänden (vorn 1,4, hinten 1,6, seitlich 2,0 mm) und 10 % Quellreserve für die Zelle.

| Variante | Breite × Höhe × Dicke (mm) | Volumen | Akku | Laufzeit im Alltag [R] | Montage | Risiko | Urteil |
|---|---|---|---|---|---|---|---|
| A: Zusatzplatine auf J1 gesteckt | 41,3 × 91,2 × 19,2 | 72 cm³ | 1050 mAh [D] | rund 10 Tage | stecken, zwei Litzen | gering | nicht gewählt, Rückfall |
| **C: J1 entfernt, Zusatzplatine mit Kabel** | **41,3 × 92,7 × 14,4** | **55 cm³** | **900 mAh** [H] | rund 8 bis 9 Tage | J1 entfernen, 11 Adern löten, Stecker an der Zusatzplatine | mittel | **gewählt** |
| D: Akku hinter der Platine (wie Rev J) | 41,3 × 90,0 × 19,2 | 72 cm³ | 500 mAh | – | – | – | verworfen: halber Akku bei gleicher Größe, reale Zelle kollidiert |
| E: flacher Akku hinter allem | 41,3 × 90,0 × 27,6 | 103 cm³ | 2100 mAh [D] | – | – | – | verworfen: Akku liegt über der Antenne |

Laufzeit gerechnet mit 30 min Aufnahme und 5 min WLAN am Tag, 80 % nutzbarer Kapazität und der Einschaltlösung aus Abschnitt 4. Ohne Messung.

![Variante C](bilder/bauraum_c_kabel.png)

Bild: [Variante A](bilder/bauraum_a_stecken.png).

**Warum C.** Die 9 mm hohe Buchse J1 bestimmt die Dicke. Ohne sie wird das Gerät 4,8 mm dünner und 24 % kleiner, der Akku verliert nur 14 %. Handgeräte liegen bis rund 16 mm Dicke gut in der Hand [A]; das erreicht nur C. Das Kabel hat an der Zusatzplatine einen Stecker, sie bleibt also abziehbar.

**J1 entfernen, ohne Heißluft:** Akku und USB ab. Kunststoff der Buchse vorsichtig wegschneiden, dann jeden der zwölf Kontakte einzeln mit dem Lötkolben abheben. Nie ziehen, solange das Lot fest ist: Sonst reißen Lötflächen ab. Danach Durchgang jeder Lötfläche und Kurzschluss zu den Nachbarn prüfen. Der Schritt lässt sich nur mit einer neuen Buchse rückgängig machen. Vorher mit gesteckter Verdrahtung alle Signale prüfen.

**Was für beide gilt**
- Sichtbare Fläche 29,1 × 66,9 mm. Oben bleibt ein breiterer Rand (rund 16 mm), unten rund 10 mm.
- Das Panel liegt vor der Antenne. Vor dem Gehäuse den Empfang mit und ohne Panel und Akku messen.
- Weiter gerechnet und nicht verfolgt: Stiftleiste ohne Kunststoffträger (17,8 mm dick, fummelig) und eine Verlängerung der Flexleitung (zusätzliche Steckstelle an der Ladungspumpe).

### Zellen

Die Typnummer nennt nur die nackte Zelle. Mit Schutzplatine kommen bis zu 2,5 mm Länge, 1 mm Breite und 0,5 mm Dicke dazu [D].

| Für | Zelle | Maß mit Schutzplatine | mAh | Preis, Stand 21.12.2026 |
|---|---|---|---|---|
| A | Akyga LP103035 (AKY0662) | höchstens 37,5 × 31 × 10,5 mm [D] | 1050 [D] | rund 25,72 PLN (Kamami, nicht bestätigt); Ropla 123 Stück, ab 2 |
| A Ersatz | Ampul 102535 | 37,5 × 26 × 10,5 mm [A] | 1000 [H] | 7,61 € |
| C | Ampul 803035 | 37,5 × 31 × 8,5 mm [A] | 900 [H] | 8,54 € |

Der Stecker der Zellen passt nicht auf J6. Fertiges Kabel: Molex PicoBlade 2181120200 (DigiKey, 2,23 €). Waveshare nennt an einer Stelle MX1.25, an anderer GH1.25. Auf den Fotos vom 23.12.2026 hat der Stecker keinen Rasthaken, das spricht für MX1.25 (PicoBlade) und gegen GH1.25; das Rastermaß ist nicht nachgemessen. An J6 liegt die schwarze Litze zur Buchse J1 hin, die rote zur USB-Seite (Foto der alten Zelle, nicht mit dem Messgerät geprüft). **J2 (Lautsprecher, „SPK“) und J6 (Akku, „BAT“) sehen gleich aus: Akku nie an SPK stecken.**

**Akkusicherheit:** nur Zellen mit Schutzschaltung. Polarität vor dem ersten Anstecken messen (J6 Pin 1 = VBAT, Pin 2 = GND). Bei Lötarbeiten Akku abziehen. Der Lader hat keinen Temperaturfühler: nicht unter 0 °C und nicht über 45 °C laden. Der Ladestrom bleibt bei 0,2 A (rund 5 h für 900 mAh, 6 h für 1050 mAh [R]).

## 3. Bedienung

Alle Tasten liegen an der **rechten Kante** unter dem Daumen der rechten Hand. Mit links bedienen Zeige- und Mittelfinger.

| Lage | Teil | Mitte ab Oberkante |
|---|---|---|
| Oberkante | USB-C mittig, Mikrofon und Ein/Aus-Schieber rechts daneben | – |
| rechts | HOCH | 17 mm |
| rechts | RUNTER | 30 mm |
| rechts | REC, die LED leuchtet durch die Kappe | 55 mm |
| links | Nadellöcher für PWR und BOOT, microSD-Schlitz | 11, 22 und 34 mm |
| Unterkante | Ladekontakte und Magnete | – |

| Bedienteil | Taster | Kraft, Hub [D] | Kappe | Erkennung |
|---|---|---|---|---|
| REC | Panasonic EVQ-P7A01P | 2,2 N, 0,2 mm | 15 × 5 mm, Schutzrand 0,8 mm höher | groß, Mulde mit Querrillen |
| HOCH | EVQ-P7J01P | 1,6 N, 0,2 mm | 10 × 4 mm, Überstand 0,6 mm | ein Punkt |
| RUNTER | EVQ-P7J01P | 1,6 N, 0,2 mm | 10 × 4 mm, Überstand 0,6 mm | glatt |
| Ein/Aus | Schieber Alps SSSS811101 | 1,5 N, 1,5 mm | 0,5 bis 1 mm versenkt | nur mit Fingernagel |

- Abstand HOCH zu RUNTER 14 mm: Vorzugswert für Handgeräte nach MIL-STD-1472H, 5.19.3. Ein Steg liegt dazwischen. REC liegt 24 mm tiefer auf halber Höhe, wo der Daumen ruht (38 mm über der Unterkante).
- Taster mit 1,35 mm Höhe passen in beide Varianten. Kappenmaße sind Vorschlag [A], Prüfung am gedruckten Muster.
- **Motor:** Vybronics VLV041235L, 12 × 4 × 3,5 mm, rechts neben dem Akku direkt am Gehäuse, rund 70 mm vom Mikrofon entfernt [R].
- **Dock:** Die Tasten drücken seitlich. Bei 1,6 N auf HOCH in 95 mm Höhe über dem Tisch braucht das 90 mm breite Dock zusammen mit dem Gerät 378 g, damit es nicht kippt. Mit zwei Stahlstücken sind es rund 530 g [R], also 40 % Reserve. Von vorn kippt es in derselben Höhe erst ab rund 2,1 N; dafür ist es 86 mm tief [R]. Fertiges Dock wiegen und ausprobieren.
- **REC im Ruhezustand:** Taste halten, bis das Gerät nach rund 0,6 s kurz vibriert, dann beginnt die Aufnahme. Die Vibration endet vor dem ersten Ton. „REC halten = Frage stellen“ gilt nur im wachen Zustand.

## 4. Zusatzplatine

Gezeichnet in [`zusatzplatine/`](zusatzplatine/zusatzplatine-schaltplan.pdf) (Stand K1, nicht gebaut). Variante C: Die Signale von J1 gehen über ein Kabel zur Zusatzplatine, zusammen mit Key2 und VBUS elf Adern, dazu ein zweites GND. Das Kabel bleibt außerhalb der Antennen-Sperrzone.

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

**Kabel, Stecker J1 der Zusatzplatine, Pin 1 unten (Seite der Antenne):**

| 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| VBUS (C33) | GND | GPIO44 | GPIO3 | SDA | SCL | 3V3 | GND | GPIO43 | GPIO2 | GPIO1 | Key2 Pin 2 |

**Abweichungen und Festlegungen aus dem Layout**

| Punkt | Festlegung | Grund |
|---|---|---|
| Stecker | Hirose DF52-12S-0.8H, 1,75 mm hoch, 1,2 A je Kontakt bei AWG 28 [D] | JST SH ist 2,96 mm hoch (KiCad-Modell), über dem ESP32 sind nur 2,72 mm frei [S]. Gegenstück DF52-12P-0.8C mit fertig gecrimpten Litzen DF52-2832PF1571-28A9-300. Nur 20 Steckzyklen [D] |
| Gate-Schutz | zusätzliche Diode 1N4148WS vom Gate nach GND | ohne sie liegen beim Wegfall von VBUS rund −5 V am Gate (erlaubt ±12 V), und der nächste Weckimpuls fiele kürzer aus |
| VDD des DRV2605L | 1 µF statt 0,1 µF | verlangt das Datenblatt [D] |
| Schieber | Hebel zur USB-C-Buchse = EIN | Kontakt 2-3 geschlossen [D], am Teil prüfen |
| LED | Kathode oben (Seite von REC), Licht nach rechts | folgt aus der Gurtzeichnung [D S. 7] und dem LCSC-Footprint. Die LED lässt sich nicht andersherum bestücken, ohne nach innen zu leuchten |
| Bestückung | alles auf der Seite zur Hauptplatine, Lötflächen für Litzen und Testpunkte auf der Rückseite | kleinste Luft zur Hauptplatine 0,65 mm (Haptiktreiber über der microSD) [R]. Vom STEP der Platine gegen `bauraum.py` geprüft, keine Kollision |
| Antenne | kein Kupfer in der Sperrzone, beide Lagen nachgerechnet: 0 mm² | im Steg liegen alle Leitungen außerhalb |
| Fußplatine | [`fussplatine/`](fussplatine/fussplatine-schaltplan.pdf), Lötflächen für die Litzen am rechten Rand | dahinter liegt keine Zelle, nur dort passen die Litzen durch |

**Nachgerechnet [R]**

| Wert | Ergebnis |
|---|---|
| LED-Strom | 4,1 mA, Grenzen 2,4 bis 4,8 mA |
| Teiler an GPIO43 | 3,21 V bei 5,0 V, 3,54 V bei 5,5 V (Grenze 3,6 V), 2,83 V bei 4,4 V (HIGH ab 2,48 V) |
| GPIO43 beim Booten HIGH | hebt VBUS nur auf 0,30 V |
| Weckimpuls an GPIO2 | 0,12 bis 0,20 s LOW, je nach Schwelle des AO3400A |
| Gate beim Wegfall von VBUS | höchstens −0,7 V |
| Ladepfad bei 0,5 A | 4,75 V am Kontakt ergeben mindestens 4,57 V an VBUS |
| Verpolung am Kontakt | **nicht abgesichert:** Die TVS begrenzt auf rund −0,8 V, der MAX40200 verträgt −0,3 V. Schutz nur durch Magnete und Erkennung im Dock |

**Fertigung:** JLCPCB Standard, 2 Lagen, **0,8 mm**, 1 oz, ENIG. Kleinste Leiterbahn 0,2 mm, Abstand 0,15 mm, Bohrung 0,3 mm. MAX40200 und die drei Mill-Max 1944 führt LCSC nicht im Original, sie kommen von DigiKey und werden von Hand gelötet. EVQ-P7A01P war bei LCSC nicht auf Lager. Die Bestückungsliste enthält die Drehung für die Nulllage der LCSC-Footprints: gegenüber KiCad D1 und Q1 +180°, U1 +270°. Trotzdem U1, Q1, D1 bis D3, J1 und SW4 in der Vorschau prüfen.

| Prüfung (22.12.2026, `kicad-cli` 10.0.9) | Zusatzplatine | Fußplatine |
|---|---|---|
| ERC | 0 Fehler, 0 Warnungen | 0 Fehler, 0 Warnungen |
| DRC mit `--schematic-parity --refill-zones` | 0 Fehler, 0 Warnungen, 0 offene Verbindungen, 0 Abweichungen | gleich |

**Vor dem Anstecken** muss die Firmware auf diese Belegung umgestellt sein. Die heutige hält GPIO44 LOW (LED dauernd an) und treibt GPIO43 gegen den Teiler.

## 5. Dock

- **2-polig laden, kein USB über das Dock.** Vier Pole brächten Flashen im Dock, legen aber zwei USB-Buchsen parallel auf dieselben Datenleitungen und führen bei offenem Kontakt Spannung. Geflasht wird über USB-C.
- **Kontakte:** Im Dock drei Federstifte Mill-Max 0907 (Plus, GND, Erkennung), im Gerät drei flache Gegenstücke Mill-Max 1944 in der Unterkante auf einer kleinen stehenden Platine, Raster 4,5 mm. Erst wenn das Gerät liegt, schaltet das Dock die Spannung ein.
- **Lage:** Das Gerät steht hochkant und lehnt rund 15° nach hinten.
- **Magnete:** in der Unterkante links und rechts der Kontakte, zwei Paare 5 × 2 mm N52, gegensinnig gepolt, höchstens 1,6 mm Abstand. Mit dem Display nach hinten eingesetzt stoßen sie sich ab. Auf dem Kopf stehend liegen Kontakte und Magnete oben: kein Halt, kein Strom. Mindestens 15 mm Abstand zu Lautsprecher und Motor, 10 mm zur Antenne [A].
- **Dock-Platine:** gezeichnet, siehe [`dock/README.md`](dock/README.md). USB-C nur für Strom (je 5,1 kΩ an CC1 und CC2), TPS25200 mit R_ILIM 169 kΩ (504 / 573 / 648 mA [R]), TVS, 40 × 34 mm.
- **Reihenfolge der Kontakte:** mit Blick auf das Display links Plus, Mitte GND, rechts Erkennung. Von unten auf das Gerät gesehen gespiegelt.
- **Dock und USB-Kabel gleichzeitig:** USB-C liegt oben und bleibt im Dock erreichbar. Das Gerät nimmt keinen Schaden, das Dock kann aber einen ausgeschalteten PC mit bis zu 0,65 A rückwärts speisen. Empfehlung: bewusst akzeptieren, USB-Kabel nur ohne Dock (Abschnitt 7).
- **Nie an J1 Pin 2 (VSYS) laden:** Der Strom ginge ungeregelt in den Akku.
- **Gehäuse:** 90 × 86 × 31 mm. Eine Rippe in der Tasche greift in die Nut hinten rechts am Gerät. In den drei falschen Lagen bleibt das Gerät 10 mm über der Auflage stehen [R]. Beschwert mit zwei Stücken Flachstahl 25 × 15 × 67 mm, darunter vier Gummifüße 10 × 2 mm. Hinten in der Mitte ist eine Aussparung, damit der USB-Stecker erreichbar bleibt.

## 6. Stückliste (Vorauswahl)

Preise netto für 1 Stück, falls nicht anders genannt, Abruf 21.12.2026, ohne Versand und Bestückung. Nichts ist bestellt.

| Ort | Teil | Bezug | Preis |
|---|---|---|---|
| Zusatz | Panasonic EVQ-P7A01P (REC), 2 × EVQ-P7J01P | DigiKey | 0,26 € (P7A01P) |
| Zusatz | Alps SSSS811101 | DigiKey, LCSC C109335 | 1,22 € / 0,15 $ |
| Zusatz, nur A | Stiftleiste Samtec TLW-106-05-G-D | DigiKey | 2,80 € |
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

- **Dock plus USB-Kabel:** bewertet in [`dock/README.md`](dock/README.md). Im Dock und in der Firmware nicht lösbar, eine mechanische Sperre passt hochkant nicht. Vollständig hilft nur eine zweite ideale Diode hinter der USB-Buchse (rund 1 €, Leiterbahn am Waveshare-Board trennen). Empfehlung: für Rev K akzeptieren, Hinweis am Dock. **Braucht Traums OK.**
- Magnete und Motor sind im Gehäuse gelöst: 0,85 mm Wand vor dem Magneten, 15,3 mm bis zum Motor [R].
- Variante C: Steg der Zusatzplatine unter der Antenne ist nur 2,8 mm breit. Leiterbahnen für REC und LED dort mit 4 mm Abstand zur Antenne führen.
- Variante A: Die Lötstifte der Stiftleiste ragen 0,8 mm heraus, die Rückwand bekommt dort eine Tasche (Restwand 1,0 mm).
- Lautsprecher: gemessen 14,45 × 10,49 × 4,27 mm (23.12.2026), Typ unbekannt. Sein Metallgehäuse liegt über Bauteilen der Hauptplatine: Isolierfolie (Kapton) dazwischen.

## 8. Messlisten

### Vor dem Layout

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

### Vor dem ersten Druck

**Nachgemessen sind nur der Lautsprecher und die Höhe an J6.** Weicht ein Wert ab, den Parameter in `cad/gehaeuse.py` oder `cad/bauraum.py` ändern und `pruefen.py` neu laufen lassen.

| Nr. | Messen | Modell | Parameter |
|---|---|---|---|
| 1 | Bauteile unter dem Lautsprecher (x 5 bis 20, y 5 bis 16): höchstes Teil | unter dem Lautsprecher sind 1,7 mm frei. Der STEP von Waveshare enthält die kleinen Teile nicht | `LAUTSPRECHER_POS` |
| 2 | Zelle mit Schutzplatine, Lage der Kabel | 37,5 × 31 × 8,5 mm | `ZELLE`, dazu `cell` in `bauraum.py` |
| 3 | Panel: Breite, Höhe, Dicke, Länge und Faltung der Flexleitung, Einstecktiefe in J10 | 14,4 mm lang [D], Radius außen 1,3 mm. Das Datenblatt nennt keinen kleinsten Radius. Spitze im ungünstigsten Fall 0,4 mm auf den Kontakten [R] | `PANEL_Y0` in `bauraum.py`, `FLEX_L`, `FLEX_R` |
| 4 | Hauptplatine: Höhe aller Teile auf der Displayseite und an der Unterkante | Träger liegt dort an | `traeger()` |
| 5 | J6 und J2 mit gestecktem Kabel: genaue Höhe | J6 rund 6,0 mm (gemessen 23.12.2026), J2 gleich angenommen. Bis zum Deckel bleiben 0,75 mm | `BOARD` in `bauraum.py` |
| 6 | Schallöffnung des Mikrofons | x 26,3, Oberseite des Teils „MIC“. Quelle: STEP von Waveshare, nicht im Repository | `MIKRO` |
| 7 | Löcher der Hauptplatine: Lage und Durchmesser | 4 × 2,1 mm | `LOECHER` |
| 8 | Zusatzplatine bestückt: Ende der Stößel, Schieberhebel in beiden Lagen, Lage der LED | Stößel x 36,5; Hebel y −5,1 und x 28,1; LED y 54,35 | `STOESSEL_X`, `HEBEL_Y`, `HEBEL_X`, `LED` |
| 9 | Stecker des eigenen USB-C-Kabels: Breite und Dicke der Umspritzung | Öffnungen im Gerät und im Dock | `frontschale()`, `kabelkanal()` |
| 10 | Motor mit Klebeband | 12 × 4 × 4,35 mm | `LRA` |
| 11 | Dicke von Schaum, Klebefilm und Silikon | Display 0,2; Kleber 0,05; Membran 0,2 mm | `KLEBER`, `MEMBRAN_T` |

Zuerst nur Schieberkappe, Tasten und Frontschale drucken und das Spiel prüfen (0,15 mm je Seite, Tasten 0,2 mm). SLS streut um 0,2 bis 0,3 mm [A], deshalb Silikon in 0,2 und 0,5 mm bereitlegen: Die Kappe soll ohne Luft außen anliegen und der Taster darf ohne Druck nicht geschaltet sein.

## 9. Dateien

| Pfad | Inhalt |
|---|---|
| `cad/bauraum.py` | Bauraumstudie. Exit-Code 1 bei Kollision in einer nicht verworfenen Variante. `--export` schreibt STEP nach `cad/out/` (nicht im Repository) und die Bilder |
| `cad/gehaeuse.py` | Gehäuse und Dock, alle Maße als Parameter. Schreibt STEP und STL nach `cad/export/` |
| `cad/pruefen.py` | Kollision mit Zusatz-, Fuß- und Dockplatine aus KiCad und mit Hüllquadern der Hauptplatine, Montageweg, Tasten, Abstände, Dock, Gewinde, Wandstärken. Rund zwei Minuten, Exit-Code 1 bei Verletzung. Kabel, Litzen und Stecker sind nicht im Modell. `NAME=WERT` ändert ein Maß für einen Lauf |
| `cad/bilder.py` | zeichnet die Bilder von Gehäuse und Dock |
| `cad/export/` | Druckteile, dazu Scheibe und Lichtleiter |
| `zusatzplatine/` | KiCad-Projekt, Schaltplan als PDF, Bilder, Stückliste, STEP. `fertigung/`: Gerber und Bestückungsliste |
| `fussplatine/` | dasselbe für die Fußplatine, ohne Bestückungsliste (alles von Hand) |
| `dock/` | Dock-Platine: KiCad-Projekt, Fertigungsdaten, Begründungen |
| `bilder/` | Varianten A und C, Gehäuse und Dock |

```
python -m venv .venv && .venv/Scripts/pip install cadquery matplotlib
.venv/Scripts/python hardware/rev-k/cad/bauraum.py
.venv/Scripts/python hardware/rev-k/cad/pruefen.py
.venv/Scripts/python hardware/rev-k/cad/gehaeuse.py
.venv/Scripts/python hardware/rev-k/cad/bilder.py
```

## 10. Gehäuse

![Gerät von vorn, hinten und rechts](bilder/gehaeuse.png)

![Explosionsansicht](bilder/gehaeuse_explosion.png)

![Schnitte: längs, durch HOCH, durch den Akku](bilder/gehaeuse_schnitt.png)

![Gerät im Dock](bilder/dock_geraet.png)

Bild: [Schnitt durch das Dock](bilder/dock_schnitt.png). Weiße Stellen in den Schnitten sind freier Raum: Man sieht durch USB-Öffnung, Kartenschlitz, Mikrofonloch und Schieberschlitz nach außen.

Zwei Schalen aus SLS PA12, 41,3 × 92,95 × 14,35 mm, über den Rand um REC 42,1 mm breit. Innen hält ein gedruckter Träger Display und Platinen.

| Punkt | Lösung | Grund |
|---|---|---|
| Höhe | 0,25 mm mehr als im Konzept | sonst liegt der Schieberhebel nur 0,4 statt 0,6 mm versenkt |
| Öffnen | eine Schraube M2 × 8 in der Nut hinten rechts, oben Zungen, seitlich Rasten | Akku tauschbar |
| Akku | klebt mit ablösbaren Streifen am Deckel, nach vorn 1,3 mm Luft | quillt frei, ohne auf das Display zu drücken |
| LED | Lichtleiter Ø 1,5 mm in der REC-Kappe | die LED der Zusatzplatine liegt hinter der 15 mm langen Kappe, nicht darunter |
| Tasten | Bund innen hält die Kappe, Silikon 0,2 mm dahinter dichtet | der Bund ist zu groß für die Öffnung. Gegen Spritzwasser gedacht, nicht geprüft |
| Zusatzplatine | liegt auf dem Träger, Rippen am Deckel halten sie über dünnes Schaumband (0,2 mm Luft) | sie hat keine Befestigungslöcher, und gedruckte Rippen allein klemmen oder klappern |
| Ladekontakte | in Schlitzen der Bodenwand, vom Deckel verschlossen | die Wand nimmt die Kraft der Federstifte auf, nicht die Lötstelle |
| Öse | zwei Löcher mit 2,6 mm Steg oben links am Deckel | **nur mit Schnur mit Sollbruch-Verbinder tragen**, sonst Gefahr am Hals |

### Montage

**LiPo:** nur Zelle mit Schutzschaltung. Nie löten, solange sie angesteckt ist. Nicht drücken, knicken oder anstechen. Eine geblähte oder beschädigte Zelle nicht einbauen und nicht laden. Laden nur zwischen 0 und 45 °C.

1. Platinen fertig löten und ohne Gehäuse testen, danach USB und Akku ab.
2. Scheibe von vorn einkleben. Magnete einkleben, die beiden gegensinnig. **Vor dem Kleben am Dock prüfen, dass sie sich anziehen.**
3. Schieberkappe einlegen, Tastenkappen von innen einsetzen, Lichtleiter in REC kleben (Bohrung vorher mit 1,6 mm aufreiben), Silikon darüber kleben.
4. Hauptplatine von hinten unter die Haken des Trägers schieben, oben zwei Schrauben M2 × 3 (Zylinderkopf, höchstens 3,8 × 1,3 mm). Display vor dem Träger **senkrecht hochstellen**, Flexleitung durch das Fenster bis zum Anschlag in J10 stecken, Verschluss schließen. Erst dann das Display ohne Knick nach unten klappen und ankleben: Danach ist der Verschluss verdeckt. Schaumrahmen auf die Vorderseite.
5. Kabel stecken, dann die Zusatzplatine auf den Träger legen, der Stecker liegt innen. Bis an die Anschläge links schieben, Spiel dort mit Klebeband ausgleichen. Alles gerade von hinten in die Frontschale setzen, der Schieberhebel greift in die Kappe. Erst danach den Motor rechts an die Wand kleben, sonst passt das Display nicht hinein.
6. Fußplatine mit den Kontakten von hinten in die Schlitze schieben, Lautsprecher einsetzen.
7. Polarität an J6 messen (Pin 1 = VBAT, Pin 2 = GND). Zelle auf den Deckel kleben, zuletzt anstecken. Keine Litze zwischen Zelle und Display.
8. Deckel oben einhängen, zuschwenken, einrasten, Schraube handfest anziehen. Lässt er sich nicht leicht schließen, wieder öffnen.

Dock: Magnete einkleben, Platine mit vier Schrauben M2 × 6 von unten festschrauben, Stahl in den Rahmen der Bodenplatte legen, Boden mit vier Schrauben M3 × 10 schließen, Füße aufkleben.
