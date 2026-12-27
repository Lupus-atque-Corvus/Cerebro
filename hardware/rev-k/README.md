# Cerebro Hardware Rev K: Konzept

Stand 28.12.2026. Gewählt ist Variante C (Abschnitt 2). Nichts davon ist gebaut oder bestellt. Hauptplatine, Display, Lautsprecher und USB-Stecker sind gemessen (Abschnitt 8), Akku, Motor und bestückte Zusatzplatine noch nicht.

Belegart: **[D]** Datenblatt oder Schaltplan, **[S]** STEP-Modell oder Zeichnung, **[H]** Händlerangabe, **[R]** gerechnet, **[A]** angenommen, **[M]** am Board gemessen.

Basis bleibt das vorhandene Waveshare ESP32-S3-ePaper-1.54G. Neu ist das Display **Good Display GDEY029T94** (2,9 Zoll, 296 × 128, Schwarz/Weiß, SSD1680). Das Gerät wird **hochkant** genutzt. Dazu kommen eine Zusatzplatine, ein größerer Akku und ein Dock.

### Entscheidungen von Traum (21. und 22.12.2026)

| Punkt | Entscheidung |
|---|---|
| Lage | **hochkant**, nicht quer. Ersetzt das Querformat aus dem Auftrag und aus Rev J, auch im Dock |
| Anordnung | **Variante C**: Akku neben der Platine, J1 entfernt, Zusatzplatine mit Kabel verbunden, 14,4 mm dick im Konzept, 15,05 mm im gezeichneten Gehäuse (Abschnitt 10) |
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

Das Panel ist 36,7 × 79 mm groß, die Hauptplatine 34 × 47,8 mm. Die 14,3 mm lange Flexleitung [M] legt die Lage fest: Die Hauptplatine sitzt oben, das Panel steht unten 36,8 mm über. Es sitzt 0,7 mm tiefer als das alte Panel, sonst reicht die Leitung nicht sicher auf die Kontakte von J10. Dahinter liegt der Akku.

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
- Sichtbare Fläche 29,1 × 66,9 mm. Am gezeichneten Gehäuse bleibt oben ein Rand von 17,9 mm, unten 10,95 mm (Abschnitt 10).
- Das Panel liegt vor der Antenne. Vor dem Gehäuse den Empfang mit und ohne Panel und Akku messen.
- Weiter gerechnet und nicht verfolgt: Stiftleiste ohne Kunststoffträger (17,8 mm dick, fummelig) und eine Verlängerung der Flexleitung (zusätzliche Steckstelle an der Ladungspumpe).

### Zellen

Die Typnummer nennt nur die nackte Zelle. Mit Schutzplatine kommen bis zu 2,5 mm Länge, 1 mm Breite und 0,5 mm Dicke dazu [D].

| Für | Zelle | Maß mit Schutzplatine | mAh | Preis, Stand 21.12.2026 |
|---|---|---|---|---|
| A | Akyga LP103035 (AKY0662) | höchstens 37,5 × 31 × 10,5 mm [D] | 1050 [D] | rund 25,72 PLN (Kamami, nicht bestätigt); Ropla 123 Stück, ab 2 |
| A Ersatz | Ampul 102535 | 37,5 × 26 × 10,5 mm [A] | 1000 [H] | 7,61 € |
| C | Ampul 803035 | 37,5 × 31 × 8,5 mm [A] | 900 [H] | 8,54 € |

Der Stecker der Zellen passt nicht auf J6. Fertiges Kabel: Molex PicoBlade 2181120200 (DigiKey, 2,23 €). Waveshare nennt an einer Stelle MX1.25, an anderer GH1.25. Auf den Fotos vom 23.12.2026 hat der Stecker keinen Rasthaken, das spricht für MX1.25 (PicoBlade) und gegen GH1.25; das Rastermaß ist nicht nachgemessen. An J6 liegt Minus zur Buchse J1 hin, Plus zur USB-Seite [M, Durchgang gegen GND am 28.12.2026]. **J2 (Lautsprecher, „SPK“) und J6 (Akku, „BAT“) sehen gleich aus: Akku nie an SPK stecken.**

**Akkusicherheit:** nur Zellen mit Schutzschaltung. Polarität vor dem ersten Anstecken messen (J6 Pin 1 = VBAT, Pin 2 = GND). Bei Lötarbeiten Akku abziehen. Der Lader hat keinen Temperaturfühler: nicht unter 0 °C und nicht über 45 °C laden. Der Ladestrom bleibt bei 0,2 A (rund 5 h für 900 mAh, 6 h für 1050 mAh [R]).

## 3. Bedienung

Alle Tasten liegen an der **rechten Kante** unter dem Daumen der rechten Hand. Mit links bedienen Zeige- und Mittelfinger.

| Lage | Teil | Mitte ab Oberkante |
|---|---|---|
| Oberkante | USB-C mittig, Mikrofon und Ein/Aus-Schieber rechts daneben | – |
| rechts | HOCH | 18 mm |
| rechts | RUNTER | 32 mm |
| rechts | REC, die LED leuchtet durch die Kappe | 56 mm |
| links oben | Öse für die Kordel, gebogener Kanal in der Ecke | – |
| Rückseite | Punktraster des Lautsprechers | 18 mm |
| Unterkante | Ladekontakte und Magnete | – |

| Bedienteil | Taster | Kraft, Hub [D] | Kappe | Erkennung |
|---|---|---|---|---|
| REC | Panasonic EVQ-P7A01P | 2,2 N, 0,2 mm | 15 × 6 mm, Schutzrand 0,8 mm höher | groß, Mulde mit Querrillen |
| HOCH | EVQ-P7J01P | 1,6 N, 0,2 mm | 10 × 4 mm, Überstand 0,6 mm | ein Punkt |
| RUNTER | EVQ-P7J01P | 1,6 N, 0,2 mm | 10 × 4 mm, Überstand 0,6 mm | glatt |
| Ein/Aus | Schieber Alps SSSS811101 | 1,5 N, 1,5 mm | 0,5 bis 1 mm versenkt | nur mit Fingernagel |

- Alle drei Tasten sitzen in der Mitte der Gehäusedicke. In der Länge folgen sie den Tastern der Zusatzplatine.
- **microSD, PWR und BOOT sind nur bei offenem Gerät erreichbar** (eine Schraube). Geflasht wird über USB-C ohne BOOT. Reagiert USB nicht mehr, muss das Gerät auf.
- Abstand HOCH zu RUNTER 13,3 mm, knapp unter dem Vorzugswert von 14 mm für Handgeräte nach MIL-STD-1472H, 5.19.3. Ein Steg liegt dazwischen. REC liegt 24 mm tiefer auf halber Höhe, wo der Daumen ruht (40 mm über der Unterkante).
- Taster mit 1,35 mm Höhe passen in beide Varianten. Kappenmaße sind Vorschlag [A], Prüfung am gedruckten Muster.
- **Motor:** Vybronics VLV041235L, 12 × 4 × 3,5 mm, rechts neben dem Akku direkt am Gehäuse, rund 66 mm vom Mikrofon entfernt [R].
- **Dock:** Die Tasten drücken seitlich. Bei 1,6 N auf HOCH in 97 mm Höhe über dem Tisch braucht das 92 mm breite Dock zusammen mit dem Gerät rund 375 g, damit es nicht kippt. Mit zwei Stahlstücken sind es rund 515 g [R], also 37 % Reserve. Von vorn kippt es in derselben Höhe erst ab rund 2,0 N; dafür ist es 86 mm tief [R]. Fertiges Dock wiegen und ausprobieren.
- **REC im Ruhezustand:** Taste halten, bis das Gerät nach rund 0,6 s kurz vibriert, dann beginnt die Aufnahme. Die Vibration endet vor dem ersten Ton. „REC halten = Frage stellen“ gilt nur im wachen Zustand.

## 4. Zusatzplatine

Gezeichnet in [`zusatzplatine/`](zusatzplatine/zusatzplatine-schaltplan.pdf) (Stand K2, nicht gebaut). K2 ergänzt gegenüber K1 nur den leeren Platz für den Bewegungssensor. Variante C: Die Signale von J1 gehen über ein Kabel zur Zusatzplatine, zusammen mit Key2 und VBUS elf Adern, dazu ein zweites GND. Das Kabel bleibt außerhalb der Antennen-Sperrzone.

```
J1  1 GPIO1  ── HOCH gegen GND
J1  3 GPIO2  ── RUNTER gegen GND ◀── Weckimpuls beim Einlegen ins Dock (AO3400A, 100 nF, 1 MΩ an VBUS)
J1  5 GPIO3  ── REC gegen GND
J1 12 GPIO44 ── LED rot nach 3V3, 330 Ω, aktiv LOW, 100 kΩ Pull-up
J1 11 GPIO43 ◀─ Teiler 100 kΩ / 180 kΩ ◀─ VBUS, dazu 10 kΩ von VBUS nach GND
J1  8 SCL, 10 SDA ── DRV2605L (0x5A) ── LRA
J1  4 3V3, 6 GND ── Versorgung
J1  2 VSYS, 7/9 USB D−/D+  nicht angeschlossen
            └── LIS2DW12 (0x19), INT1 ── Diode ── Gate des AO3400A   nicht bestückt
Litze Key2 Pin 2 (mittlerer Fuß) ◀── Schieber gegen GND (EIN = geschlossen)
Litze VBUS (große Diode unter USB, linker Kontakt) ◀── MAX40200 ◀── 4,7 µF, 10 kΩ nach GND, TVS ◀── Ladekontakt +
```

| Punkt | Festlegung | Grund |
|---|---|---|
| Schieber | an **Key2 Pin 2**, das ist der mittlere Fuß von PWR [M], nicht am Netz GPIO18 | dazwischen liegt D8; an GPIO18 schaltet das Board im Akkubetrieb nicht ein [D] |
| Ruhestrom | GPIO17 wach HIGH, **im Deep-Sleep LOW** | hält der Schieber, ist GPIO17 im Schlaf unnötig und kostet nur rund 2,6 mA [R]. Zusatzstrom dann 0,38 statt 3,3 mA. **Ändert eine Regel in `CLAUDE.md`, braucht Traums OK** |
| GPIO42, GPIO6 | im Schlaf HIGH oder hochohmig | auf LOW je 0,33 mA [R] |
| Teiler | 100 kΩ / 180 kΩ plus 10 kΩ Ableitung | 100 kΩ / 100 kΩ aus Rev J erreicht den HIGH-Pegel nicht sicher |
| Diode | MAX40200 statt Schottky | mit Schottky blieben bei 4,75 V am Kontakt nur 4,41 V, der Lader startet erst bei 4,5 V. LM66100 (0,33 €) ist die günstigere Alternative, lässt die Kontakte beim Abnehmen mit gestecktem USB aber unter 5 V |
| Wecken | VBUS-Impuls auf GPIO2 | GPIO43 kann nicht wecken. Die Firmware verwirft RUNTER, wenn gleichzeitig VBUS erscheint |
| Regeln aus `CLAUDE.md` | Motor nie während einer Aufnahme, LED bei jeder Aufnahme an | setzt die Firmware durch. LED an GPIO44 flackert beim Start nicht (Issue #7) |
| I²C | keine Pull-ups | das Board hat 4,7 kΩ |

**Lötpunkte auf der Hauptplatine** [M, Durchgang am 28.12.2026], Blick auf die Rückseite, USB oben:
- **J1:** GND ist der rechte Fuß in Reihe 3, also Pin 6. Pin 1 liegt links oben (Platinenrand, USB-Seite), Pin 2 rechts oben, ungerade Nummern links. Vor dem Löten Pin 4 gegen 3V3 und Pin 2 gegen VSYS prüfen.
- **Key2 Pin 2:** mittlerer Fuß von PWR. Die beiden äußeren sind GND. Die zwei kleinen Dioden zwischen PWR und BOOT haben keinen Durchgang dorthin.
- **VBUS:** linker Kontakt der großen Diode unter der USB-Buchse, verbunden mit dem zweiten USB-Beinchen von links. C33 aus dem Schaltplan ist auf der Platine nicht beschriftet. Vor dem Löten prüfen, dass der Punkt keinen Durchgang zu GND hat.

**Kabel, Stecker J1 der Zusatzplatine, Pin 1 unten (Seite der Antenne):**

| 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| VBUS | GND | GPIO44 | GPIO3 | SDA | SCL | 3V3 | GND | GPIO43 | GPIO2 | GPIO1 | Key2 Pin 2 |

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
| Fußplatine | [`fussplatine/`](fussplatine/fussplatine-schaltplan.pdf), Lötflächen für die Litzen am rechten Rand | dahinter liegt keine Zelle, nur dort passen die Litzen durch. Um den Pluskontakt sind 0,6 mm frei: Sein Flansch (Ø 3,18 mm [D]) ist breiter als die Lötfläche und läge sonst beim kleinsten Versatz über der Massefläche |

**Platz für einen Bewegungssensor (nicht bestückt, Entscheidung Traum 23.12.2026)**

| Punkt | Festlegung | Grund |
|---|---|---|
| Teil | ST LIS2DW12TR (LCSC C189624), 2 × 2 × 0,7 mm, dazu C6 100 nF und D4 1N4148WS. Alle drei nur gemeinsam bestücken | 0,38 µA bei 1,6 Hz, 50 nA abgeschaltet [D] |
| I²C-Adresse | 0x19, SA0 an 3V3 | 0x18 belegt der Codec ES8311 |
| Wecken | INT1 über D4 auf das Gate des AO3400A, der GPIO2 auf LOW zieht | kein weiterer Pin frei. INT1 treibt nach dem Einschalten fest LOW [D] und würde ohne Diode das Gate festhalten, das Wecken im Dock fiele aus |
| Gate bei INT1 HIGH | rund 2,6 bis 2,9 V, der AO3400A braucht höchstens 1,45 V [D] | Diode zieht 0,4 bis 0,7 V ab [R] |
| Firmware | Unterbrechung nicht verriegeln, sonst bleibt RUNTER gedrückt. Ob Bewegung oder RUNTER geweckt hat, steht im Statusregister des Sensors | noch nicht geschrieben |
| Bestücken | nur mit Lötpaste und Heißluft oder bei JLCPCB | die Kontakte liegen unter dem Gehäuse |

**Nachgerechnet [R]**

| Wert | Ergebnis |
|---|---|
| LED-Strom | 4,1 mA, Grenzen 2,4 bis 4,8 mA |
| Teiler an GPIO43 | 3,21 V bei 5,0 V, 3,54 V bei 5,5 V (Grenze 3,6 V), 2,83 V bei 4,4 V (HIGH ab 2,48 V) |
| GPIO43 beim Booten HIGH | hebt VBUS nur auf 0,30 V |
| Weckimpuls an GPIO2 | 0,12 bis 0,20 s LOW, je nach Schwelle des AO3400A |
| Gate beim Wegfall von VBUS | höchstens −0,7 V |
| Ladepfad bei 0,5 A | 4,75 V am Kontakt ergeben rund 4,57 V an VBUS. Angesetzt sind 175 mV am MAX40200; für das Gehäuse SOT-23 nennt das Datenblatt nur typische Werte (rund 90 mV bei 25 °C, 108 mV bei 85 °C), keine Obergrenze |
| Verpolung am Kontakt | **nicht abgesichert:** Die TVS begrenzt auf rund −0,8 V, der MAX40200 verträgt −0,3 V. Schutz nur durch Magnete und Erkennung im Dock |

**Fertigung:** JLCPCB Standard, 2 Lagen, **0,8 mm**, 1 oz, ENIG. Kleinste Leiterbahn 0,2 mm, Abstand 0,15 mm, Bohrung 0,3 mm. MAX40200 und die drei Mill-Max 1944 führt LCSC nicht im Original, sie kommen von DigiKey und werden von Hand gelötet. EVQ-P7A01P war bei LCSC nicht auf Lager. Die Bestückungsliste enthält die Drehung für die Nulllage der LCSC-Footprints: gegenüber KiCad D1 und Q1 +180°, U1 +270°. Trotzdem U1, Q1, D1 bis D3, J1 und SW4 in der Vorschau prüfen.

| Prüfung (23.12.2026, `kicad-cli` 10.0.9) | Zusatzplatine | Fußplatine |
|---|---|---|
| ERC | 0 Fehler, 0 Warnungen | 0 Fehler, 0 Warnungen |
| DRC mit `--schematic-parity --refill-zones` | 0 Fehler, 0 Warnungen, 0 offene Verbindungen, 0 Abweichungen | gleich |

**Vor dem Anstecken** muss die Firmware auf diese Belegung umgestellt sein. Die heutige hält GPIO44 LOW (LED dauernd an) und treibt GPIO43 gegen den Teiler.

## 5. Dock

- **2-polig laden, kein USB über das Dock.** Vier Pole brächten Flashen im Dock, legen aber zwei USB-Buchsen parallel auf dieselben Datenleitungen und führen bei offenem Kontakt Spannung. Geflasht wird über USB-C.
- **Kontakte:** Im Dock drei Federstifte Mill-Max 0907 (Plus, GND, Erkennung), im Gerät drei flache Gegenstücke Mill-Max 1944 in der Unterkante auf einer kleinen stehenden Platine, Raster 4,5 mm. Erst wenn das Gerät liegt, schaltet das Dock die Spannung ein.
- **Lage:** Das Gerät steht hochkant und lehnt rund 15° nach hinten.
- **Magnete:** in der Unterkante links und rechts der Kontakte, zwei Paare 5 × 2 mm N52, gegensinnig gepolt, höchstens 1,6 mm Abstand. Mit dem Display nach hinten eingesetzt stoßen sie sich ab. Auf dem Kopf stehend liegen Kontakte und Magnete oben: kein Halt, kein Strom. Bei 1,45 mm Abstand ziehen beide Paare zusammen mit rund 4,6 N, die Federstifte drücken mit rund 1,8 N dagegen [R]. Mindestens 15 mm Abstand zu Lautsprecher und Motor, 10 mm zur Antenne [A].
- **Dock-Platine:** gezeichnet, siehe [`dock/README.md`](dock/README.md). USB-C nur für Strom (je 5,1 kΩ an CC1 und CC2), TPS25200 mit R_ILIM 169 kΩ (504 / 573 / 648 mA [R]), TVS, 40 × 34 mm.
- **Reihenfolge der Kontakte:** mit Blick auf das Display links Plus, Mitte GND, rechts Erkennung. Von unten auf das Gerät gesehen gespiegelt.
- **Dock und USB-Kabel gleichzeitig:** USB-C liegt oben und bleibt im Dock erreichbar. Das Gerät nimmt keinen Schaden, das Dock kann aber einen ausgeschalteten PC mit bis zu 0,65 A rückwärts speisen. Entschieden: bewusst akzeptieren, Hinweis „USB-Kabel nur ohne Dock“ (Abschnitt 7).
- **Nie an J1 Pin 2 (VSYS) laden:** Der Strom ginge ungeregelt in den Akku.
- **Gehäuse:** 92 × 86 × 31 mm. Eine Rippe in der Tasche greift in die Nut hinten rechts am Gerät. In den drei falschen Lagen bleibt das Gerät 9 mm über der Auflage stehen [R]. Beschwert mit zwei Stücken Flachstahl 25 × 15 × 63 mm, darunter vier Gummifüße 10 × 2 mm. Hinten in der Mitte ist eine Aussparung, damit der USB-Stecker erreichbar bleibt.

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
| Zusatz, nicht bestückt | ST LIS2DW12TR, 100 nF, 1N4148WS | LCSC C189624, C14663, C2128 | nicht abgefragt |
| Dock | TPS25200DRVR | LCSC C128401 | 1,11 $ |
| Dock | USB-C TYPE-C-31-M-12 | LCSC C165948 | 0,19 $ |
| Dock | 3 × Mill-Max 0907-0-15-20-75-14-11-0 | DigiKey | 1,02 € |
| beide | 4 × Magnet S-05-02-N52N | supermagnete | 0,31 € (ab 10) |
| Akku | siehe Abschnitt 2 | | |

## 7. Offene Punkte für das Layout

- **Dock plus USB-Kabel:** bewertet in [`dock/README.md`](dock/README.md). Im Dock und in der Firmware nicht lösbar, eine mechanische Sperre passt hochkant nicht. Vollständig hilft nur eine zweite ideale Diode hinter der USB-Buchse (rund 1 €, Leiterbahn am Waveshare-Board trennen). Entscheidung Traum: für Rev K akzeptieren, Hinweis „USB-Kabel nur ohne Dock“ am Dock.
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

Gemessen am 27.12.2026 mit dem Messschieber und im Modell eingetragen, in mm:

| Teil | Gemessen | Vorher angenommen |
|---|---|---|
| Hauptplatine | 34,04 × 47,84 × 0,92 | 34 × 47,8 × 1,0 |
| Löcher, Mitte zu Mitte (Durchmesser 2,02) | 28,02 × 44,01 | 28 × 44 |
| Mikrofon, Mitte zur Seitenkante | 7,69 | 7,7 |
| Panel | 36,76 × 79,03 × 1,21 | 36,7 × 79 × 1,2 |
| Flexleitung | 14,30 | 14,4 |
| Umspritzung des USB-C-Steckers | 10,85 × 6,35 | höchstens 12,35 × 6,5 |
| Taster PWR, BOOT baugleich | 3,46 | 3,3 |
| microSD-Halter | 1,98 | 1,85 |
| Spule L9, Aufdruck 470 (im Modell `spule_l1`) | 1,91 | 2,8 |
| J2 / J6 mit Stecker und zur Seite gebogenem Kabel | 6,98 / 6,97 | 6,0 |
| Höchstes Teil unter dem Lautsprecher | 1,05 | höchstens 1,7 |
| Displaybuchse J10 | 2,13 | 2,0 |

Folgen im Modell: Panel 0,2 mm tiefer, Zusatzplatine 0,15 mm weiter hinten, zwei Taschen im Deckel über J2 und J6 (Restwand 1,0 mm). Weicht ein weiterer Wert ab, den Parameter in `cad/gehaeuse.py` oder `cad/bauraum.py` ändern und `pruefen.py` neu laufen lassen.

| Nr. | Messen | Modell | Parameter |
|---|---|---|---|
| 1 | erledigt: Bauteile unter dem Lautsprecher | 1,05 mm, frei sind 1,7 mm | `LAUTSPRECHER_POS` |
| 2 | Zelle mit Schutzplatine, Lage der Kabel | 37,5 × 31 × 8,5 mm | `ZELLE`, dazu `cell` in `bauraum.py` |
| 3 | Panel und Flexleitung gemessen, offen: Radius der Faltung, Einstecktiefe in J10 | Radius außen 1,3 mm. Das Datenblatt nennt keinen kleinsten Radius. Spitze im ungünstigsten Fall 0,5 mm auf den Kontakten [R] | `PANEL_Y0` in `bauraum.py`, `FLEX_L`, `FLEX_R` |
| 4 | Hauptplatine: Höhe aller Teile auf der Displayseite und an der Unterkante | Träger liegt dort an | `traeger()` |
| 5 | erledigt: J6 und J2 mit gestecktem Kabel | 6,98 mm, darüber 0,3 mm Luft in der Tasche des Deckels. Mit dem endgültigen Akkukabel wiederholen | `STECKER_Z` in `bauraum.py`, `STECKER_LUFT` |
| 6 | Schallöffnung des Mikrofons | x 26,3, Oberseite des Teils „MIC“. Quelle: STEP von Waveshare, nicht im Repository | `MIKRO` |
| 7 | erledigt: Löcher der Hauptplatine | 4 × 2,1 mm, gemessen 2,02 (Spitzen messen in kleinen Löchern eher zu klein). M2-Schraube probieren | `LOECHER` |
| 8 | Zusatzplatine bestückt: Ende der Stößel, Schieberhebel in beiden Lagen, Lage der LED | Stößel x 36,5; Hebel y −5,1 und x 28,1; LED y 54,35 | `STOESSEL_X`, `HEBEL_Y`, `HEBEL_X`, `LED` |
| 9 | erledigt: Stecker des eigenen USB-C-Kabels | 10,85 × 6,35 mm, passt | `frontschale()`, `kabelkanal()` |
| 10 | Motor mit Klebeband | 12 × 4 × 4,35 mm | `LRA` |
| 11 | Dicke von Schaum, Klebefilm und Silikon | Display 0,2; Kleber 0,05; Membran 0,2 mm | `KLEBER`, `MEMBRAN_T` |

Zuerst nur Schieberkappe, Tasten und Frontschale drucken und das Spiel prüfen (0,15 mm je Seite, Tasten 0,2 mm). MJF und SLS streuen um ± 0,3 mm, Materialise verlangt zwischen Bauteilen 0,6 mm. Unsere Spalte sind enger: Der erste Druck braucht Nacharbeit oder angepasste Spalte. Außerdem Silikon in 0,2 und 0,5 mm bereitlegen: Die Kappe soll ohne Luft außen anliegen und der Taster darf ohne Druck nicht geschaltet sein.

## 9. Dateien

| Pfad | Inhalt |
|---|---|
| `cad/bauraum.py` | Bauraumstudie. Exit-Code 1 bei Kollision in einer nicht verworfenen Variante. `--export` schreibt STEP nach `cad/out/` (nicht im Repository) und die Bilder |
| `cad/gehaeuse.py` | Gehäuse und Dock, alle Maße als Parameter. Schreibt STEP und STL nach `cad/export/` |
| `cad/pruefen.py` | Kollision mit Zusatz-, Fuß- und Dockplatine aus KiCad und mit Hüllquadern der Hauptplatine, Montageweg, Tasten, Abstände, Dock, Gewinde, Wandstärken. Rund zwei Minuten, Exit-Code 1 bei Verletzung. Kabel, Litzen und Stecker sind nicht im Modell. `NAME=WERT` ändert ein Maß für einen Lauf |
| `cad/festigkeit.py` | Sturz als Finite-Elemente-Rechnung, dazu Öse, Schrauben, Rasten und Dichtung. Rund 20 Minuten. Zahl als Argument: Fallhöhe in m |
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

Bild: [Schnitt durch das Dock](bilder/dock_schnitt.png). Weiße Stellen in den Schnitten sind freier Raum: Man sieht durch USB-Öffnung, Mikrofonloch und Schieberschlitz nach außen.

Zwei Schalen aus MJF PA12, 42,9 × 95,75 × 15,05 mm, über den Rand um REC 43,7 mm breit. Der Rand um die Anzeige ist links und rechts 6,9 mm, oben 17,9 mm und unten 10,95 mm breit (Entscheidung Traum 23.12.2026: unten so kurz wie möglich). Oben geht nicht weniger: 9,1 mm toter Rand des Panels, darüber Faltung der Flexleitung und USB-Buchse. Höher rücken kann das Display nicht, die Flexleitung hat nur 0,4 mm Reserve. Innen hält ein gedruckter Träger Display und Platinen.

| Punkt | Lösung | Grund |
|---|---|---|
| Größe | 1,6 × 3,05 × 0,65 mm mehr als im Konzept | Platz für die umlaufende Dichtnut, vertiefte Scheibe |
| Scheibe | 0,3 mm unter der Vorderkante | beim Sturz auf die Fläche trifft der Rahmen zuerst |
| Dichtung | Silikonschaum 0,8 × 1,0 mm in einer Nut des Deckels, ohne Unterbrechung außen um alle Öffnungen | Staub und Spritzwasser |
| Lautsprecher | 31 Löcher Ø 1,1 mm im Raster 1,8 mm, dahinter Schutzmembran aus ePTFE | rund 29 mm² offene Fläche |
| Öffnen | eine Schraube M2 × 8 unten rechts, oben Zungen, seitlich Rasten | Akku tauschbar |
| Akku | klebt mit ablösbaren Streifen am Deckel, nach vorn 1,3 mm Luft | quillt frei, ohne auf das Display zu drücken |
| LED | Lichtleiter Ø 1,5 mm in der REC-Kappe | die LED der Zusatzplatine liegt hinter der 15 mm langen Kappe, nicht darunter |
| Tasten | Bund innen hält die Kappe, Silikon 0,2 mm dahinter dichtet | der Bund ist zu groß für die Öffnung. Gegen Spritzwasser gedacht, nicht geprüft |
| Zusatzplatine | liegt auf dem Träger, Rippen am Deckel halten sie über dünnes Schaumband (0,2 mm Luft) | sie hat keine Befestigungslöcher, und gedruckte Rippen allein klemmen oder klappern |
| Ladekontakte | in runden Löchern der Bodenwand, von innen mit Silikon abgedichtet, Stützen am Deckel hinter der Platine | die Stützen nehmen die Kraft der Federstifte auf, nicht die Lötstelle |
| Öse | gebogener Kanal Ø 1,9 mm in der oberen linken Ecke, mittig in der Dicke, nach innen geschlossen, für Kordel bis 1,5 mm | **nur mit Schnur mit Sollbruch-Verbinder tragen**, sonst Gefahr am Hals |

### Sturz und Festigkeit

Gerechnet mit `cad/festigkeit.py` [R], **kein Nachweis**: linear elastisch, Boden starr, Schalen und Träger gelten als verklebt, die ganze Energie verformt das Gehäuse. Werkstoff MJF PA12 mit 48 MPa und 1700 MPa Steifigkeit. Masse 68 g (Einbauten 48 g angenommen), Fallhöhe 2 m, 6,3 m/s, 1,3 J.

| Aufprall | Verzögerung | 99 % des Gehäuses unter | Anteil über 48 MPa |
|---|---|---|---|
| Ecke oben rechts | 850 g | 33 MPa | 1,6 % |
| Ecke mit Öse | 770 g | 27 MPa | 1,4 % |
| Ecke unten, schräg | 180 g | 15 MPa | 0,5 % |
| lange Kante | 3300 g | 39 MPa | 1,5 % |
| Oberkante | 7400 g | 34 MPa | 0,4 % |
| flach auf das Display | 6900 g | 53 MPa | 1,3 % |
| flach auf den Rücken | 11 000 g | 72 MPa | 2,7 % |

Die Spalte „99 %“ und die letzte Spalte zählen verschieden: Die 99 % gelten erst ab 5 mm neben der Aufprallstelle.

- **Gehäuse:** Auf Ecken und Kanten bleiben Druckstellen, ein Bruch ist nicht zu erwarten. Flach auf dem Rücken liegt die Spannung stellenweise über der Festigkeit, höchste Stelle an der Wand neben REC (y 40).
- **Schwachstelle ist das Displayglas.** Flach aufprallend ergibt die Abschätzung 140 bis 240 MPa, angenommen erträgt es rund 50. Das ist der ungünstigste Fall (starrer Boden, exakt plan, Glas nur am Rand gehalten), aber **2 m flach auf Beton übersteht das Display nach dieser Rechnung nicht sicher**. Abhilfe wäre eine weiche Hülle mit rund 2 mm Federweg.
- **Öse:** Steg 1,2 mm, bei 100 N Zug 25 MPa. Der Sicherheitsverschluss der Kordel muss vorher aufgehen.
- **Deckel:** Schraube rund 350 N Ausreißkraft. Links unten halten nur Rasten, das Aufspringen beim Sturz ist nicht gerechnet. Rasten 0,7 % Dehnung. Die Dichtung drückt mit rund 4 N dagegen.
- Vor einer Serie: ein Muster je zweimal aus 1 m und 2 m auf alle Ecken, Kanten und Flächen fallen lassen.

### Dichtheit

Ziel ist Schutz gegen Staub und Spritzwasser, etwa IP54. **Nicht geprüft und nicht zugesagt.** Untertauchen ist nicht vorgesehen.

| Stelle | Lösung | Rest |
|---|---|---|
| Trennfuge | umlaufende Dichtung | Stoß der Schnur verkleben |
| Tasten | Silikonmembran von innen | Klebung |
| Lautsprecher, Mikrofon | Membran aus ePTFE | dämpft den Ton etwas, am Muster messen |
| USB-C | Stopfen aus TPU, Dichtrahmen innen | **ohne Stopfen offen** |
| Ein/Aus-Schieber | nur enger Spalt | **schwächste Stelle** |
| Schrauben, Kontakte | O-Ring, Silikon | – |

### Herstellung

| Verfahren | Eignung |
|---|---|
| **MJF, PA12** | **empfohlen.** Keine Stützen, in allen Richtungen ähnlich fest (48 bis 57 MPa, [Studie](https://mdpi.com/1996-1944/11/8/1472)) |
| SLS, PA12 | geht ebenso, Regeln fast gleich |
| FDM | nur als Passmuster. Stützen in Taschen und Ösenkanal, Schichten trennen sich beim Sturz, Wände schwer dicht |
| SLA-Harz | nur als Ansichtsmuster, übliche Harze brechen beim Sturz |
| Spritzguss | erst bei großer Stückzahl. Öse und seitliche Öffnungen brauchen Schieber, Wandstärken müssten angeglichen werden |

`pruefen.py` prüft je Druckteil: ein geschlossener Körper, kein eingeschlossenes Pulver, STL ohne offene Kanten, Mindestwand. Regeln von [Materialise](https://www.materialise.com/en/academy/industrial/design-am/pa12-mjf) und wo wir abweichen:

| Regel | Unser Teil |
|---|---|
| Wand mindestens 1 mm | Außenwände 1,6 bis 2,8 mm. Einzelne Stellen 0,6 bis 0,9 mm: Lippe unter der Scheibe, Haut über den Magneten, Bund der Tasten, Wand neben Dichtnut und Taschen. Schieberkappe 0,4 mm. Vor der Bestellung vom Dienstleister bestätigen lassen |
| Loch mindestens 1 mm | Lautsprecher 1,1 mm, Mikrofon 1,0 mm. Nach dem Druck durchstechen |
| Kanal mindestens 3 mm | Öse 1,9 mm, aber nur 6 mm lang und beidseitig offen. Pulver mit Draht ausräumen |
| Spalt zwischen Bauteilen 0,6 mm | 0,15 bis 0,2 mm je Seite. Zuerst Frontschale und Tasten drucken, dann Spalte anpassen |

Scheibe: PMMA oder Polycarbonat gelasert, kein Druckteil. Polycarbonat bricht beim Sturz später. Dichtungen und Membranen sind Zuschnitte, der USB-Stopfen ist TPU.

### Montage

**LiPo:** nur Zelle mit Schutzschaltung. Nie löten, solange sie angesteckt ist. Nicht drücken, knicken oder anstechen. Eine geblähte oder beschädigte Zelle nicht einbauen und nicht laden. Laden nur zwischen 0 und 45 °C.

1. Platinen fertig löten und ohne Gehäuse testen, danach USB und Akku ab.
2. Scheibe von vorn einkleben. Magnete einkleben, die beiden gegensinnig. **Vor dem Kleben am Dock prüfen, dass sie sich anziehen.**
3. Schieberkappe einlegen, Tastenkappen von innen einsetzen, Lichtleiter schräg in REC kleben (Bohrung vorher mit 1,6 mm aufreiben), klares Silikon darüber kleben. Schallmembran am Mikrofonloch und Dichtrahmen an der USB-Öffnung von innen aufkleben.
4. Hauptplatine von hinten unter die Haken des Trägers schieben, oben zwei Schrauben M2 × 3 (Zylinderkopf, höchstens 3,8 × 1,3 mm). Display vor dem Träger **senkrecht hochstellen**, Flexleitung durch das Fenster bis zum Anschlag in J10 stecken, Verschluss schließen. Erst dann das Display ohne Knick nach unten klappen und ankleben: Danach ist der Verschluss verdeckt. Schaumrahmen auf die Vorderseite.
5. Kabel stecken, dann die Zusatzplatine auf den Träger legen, der Stecker liegt innen. Bis an die Anschläge links schieben, Spiel dort mit Klebeband ausgleichen. Alles gerade von hinten in die Frontschale setzen, der Schieberhebel greift in die Kappe. Erst danach den Motor rechts an die Wand kleben, sonst passt das Display nicht hinein.
6. Fußplatine 3 mm höher einlegen, dann mit den Kontakten nach unten in die Löcher schieben und rundum mit Silikon abdichten. Schallmembran, Schaumrahmen und Lautsprecher in den Deckel setzen.
7. Polarität an J6 messen (Pin 1 = VBAT, Pin 2 = GND). Zelle auf den Deckel kleben, zuletzt anstecken. Keine Litze zwischen Zelle und Display.
8. Dichtung in die Nut des Deckels legen, Stoß unten mittig verkleben. Deckel oben einhängen, zuschwenken, einrasten. Schraube mit O-Ring 2 × 0,5 unter dem Kopf handfest anziehen. USB-Stopfen einsetzen. Lässt er sich nicht leicht schließen, wieder öffnen.

Dock: Magnete einkleben, Platine mit vier Schrauben M2 × 6 von unten festschrauben, Stahl in den Rahmen der Bodenplatte legen, Boden mit vier Schrauben M3 × 10 schließen, Füße aufkleben.
