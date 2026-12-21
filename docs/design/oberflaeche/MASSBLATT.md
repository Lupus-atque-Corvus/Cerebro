# Cerebro Geräte-Oberfläche: Maßblatt (Entwurf 1, Stand 20.12.2026)

Alle Maße in Pixeln, Ursprung oben links, 200 × 200, 1 Bit. Schriften siehe `SCHRIFTLISTE.md`. Kürzel: F6 = 6×10, F7 = 7×13, F8 = 8×16, F12 = 12×24, F16 = 16×32. `x, y` ist immer die linke obere Ecke der Zeichenzelle.

## 1. Gestaltungsprinzip „Etikett auf Perforation“

- Raster 4 px, Rand links und rechts 4 px (Inhalt x 4 bis 195), senkrechter Rhythmus 8 px.
- Jeder Bildschirm ist ein Zettel: oben und unten eine **Perforationslinie** (2 px dick, 4 px Strich, 4 px Lücke, x 8 bis 191) mit **Stanzkerben** an beiden Rändern (Kreisrand, Radius 5, 1 px, Mittelpunkt x 0 und x 199).
- Gruppen im Inhalt beginnen mit einem **Etikett**: invertierte Fläche, F6, innen 3 px links und rechts, Höhe 12. Rechts davon läuft eine fein gepunktete Linie (2 px, 2 an, 2 aus) bis x 196 und gliedert den Block.
- **Tastensymbole** bilden die Gerätetasten nach: HOCH (Dreieck nach oben), RUNTER (Dreieck nach unten) je 11 × 11, REC (Punkt) 17 × 11. Sie ersetzen „HOCH:“ und so weiter in der Fußzeile. Die Beschriftung daneben nennt die Wirkung als Wort.
- Auswahl: invertierte Zeile x 2 bis 197, Ecken mit Radius 3 gerundet.
- Zustandswechsel immer zusätzlich als Wort (REC, PAUSE, WLAN mit Durchstreichung, Aus/An).

## 2. Zonen

| Zone | y von bis | Inhalt |
|---|---|---|
| Kopfzeile | 0 bis 13 | Text F6 bei y 3 |
| Perforation oben | 14 bis 15 | Linie y 14 und 15, Kerben Mitte y 15 |
| Inhalt | 18 bis 183 | je nach Bildschirm |
| Perforation unten | 185 bis 186 | Linie y 185 und 186, Kerben Mitte y 186 |
| Fußzeile | 188 bis 198 | Tastensymbole y 188, Text F6 bei y 188 |

## 3. Kopfzeile (alle Bildschirme)

| Element | Position | Maß |
|---|---|---|
| Akku | x 4, y 3 | Rahmen 15 × 8 (1 px), Nippel 2 × 4 bei x 19, Füllung innen 11 px breit nach Prozent; ohne Messung leer |
| Prozent | x 24, y 3, F6 | „76%“, ohne Messung „--“ |
| WLAN-Symbol | x 54, y 3 | vier Balken 2 px breit, Höhen 2/4/6/8, Abstand 3; ohne Verbindung nur Umriss |
| WLAN-Wort | x 68, y 3, F6 | „WLAN“; ohne Verbindung Durchstreichung 1 px bei y 7, x 66 bis 91 |
| Aufnahmen | Symbol x 100, y 3 (7 × 8), Zahl x 110, F6 | nur bei Anzahl > 0, ab 100 „99+“ |
| Stand | rechtsbündig bis x 196, y 3, F6 | „Stand HH:MM“ (englisch „As of HH:MM“); ohne gestellte Uhr entfällt |

## 4. Bildschirme

**01, 02, 16 Start**
- Kalenderblatt: schwarz x 4, y 20, 40 × 28; zwei Ringlöcher 3 × 3 bei (11, 21) und (34, 21); Tageszahl F12 weiß, Mitte x 24, y 24. Ohne Uhr: „--“.
- Wochentag: x 52, y 20, F8. Monat und Jahr: x 52, y 36, F7. Ohne Uhr stattdessen „Uhr nicht gestellt“ bei x 52, y 20, F8.
- Etikett Termin/Aufgabe (mit „· HH:MM UHR“): x 4, y 53. Text: x 4, y 67 und y 83, F8, 24 Zeichen je Zeile, 2 Zeilen. Leer: Etikett „ALS NÄCHSTES“, Text „Nichts geplant“.
- Etikett Briefing: x 4, y 104. Text: x 4, y 118 + 13 · n, F7, 27 Zeichen, 5 Zeilen (n = 0 bis 4, letzte Zeile bis y 183). Leer: „Noch kein Briefing“ in F7.
- Fußzeile: HOCH „Briefing“, RUNTER „Menü“, REC „Aufnahme“.
- 16: identisch, Puffer um 180° gedreht (Spiegelung beim Zeichnen, nicht im Entwurf).

**03, 04 Menü**
- Zeilen: y = 19 + 23 · r (r = 0 bis 6), Auswahlbalken Höhe 21.
- Tastenkappe mit Nummer: x 7, y + 3, 21 × 15 (1 px Rahmen), Zahl F7 mittig; bei Auswahl invertiert. Nummern laufen über beide Seiten durch (1 bis 12).
- Beschriftung: x 35, y + 3, F8, höchstens 20 Zeichen (mit Standard-Markierung 16), danach „…“.
- Standard-Markierung „Std“: Kasten 24 × 13 bei x 172, y + 4, F6, innen 3 px.
- Fußzeile: HOCH/RUNTER „wählen“, REC „öffnen“, rechts „Seite n/m“ (F6, bis x 196).

**05, 06 Aufnahme**
- Banner x 4, y 20, 192 × 36. REC: schwarz; weißer Punkt Radius 9 mit weißem Ring Radius 15 (2 px) bei Mittelpunkt (26, 38); „REC“ F16 weiß, x 54, y 22, doppelt gedruckt (fett); Tonwellenbild: 9 Balken 4 px breit, Abstand 7, ab x 128, Höhen 8/16/24/12/20/6/14/22/10, mittig auf y 38.
- PAUSE: Banner nur Umriss (2 px), zwei Balken 6 × 20 bei x 16 und x 27, y 28; „PAUSE“ F16 schwarz, x 54, y 22, fett; flache Linie aus 7 Punkten 4 × 2 ab x 144.
- Plugin-Name: x 4, y 62 und 86, F12, 16 Zeichen je Zeile, 2 Zeilen. „seit HH:MM Uhr“: x 4, y 62 + 24 · Zeilen + 6, F8.
- Etikett TASTEN: x 4, y 134. Drei Zeilen y 152, 168, 184 (Tastensymbol bei y + 2, Text x 27, F8): REC „beenden und speichern“, HOCH „Marker setzen“, RUNTER „Pause“ (PAUSE-Zustand: „fortsetzen“). Keine Fußzeile.
- Einmal gezeichnet, kein Zähler.

**07 bis 10 Meldungen**
- Stempel: Mittelpunkt (100, 52), Radius 21. Gespeichert: Ring 3 px mit Haken. Fehler: schwarze Scheibe mit weißem Ausrufezeichen. Synchronisieren: Ring mit Lücke und Pfeilspitze. WLAN: Ring mit Funkfächer (3 Bögen, 3 px) und Punkt.
- Titel: F12, mittig x 100, y 84. Satz: F7, mittig, y 118 + 14 · n, 26 Zeichen, 4 Zeilen.
- Fußzeile: HOCH + RUNTER + REC „zum Start“.

**17 WLAN-Zugang**
- Titel F8 x 4, y 22. Etikett NETZ y 42, Netzname F12 x 4, y 56. Etikett PASSWORT y 88, Rahmen 2 px x 4, y 102, 192 × 40, Passwort F16 mittig, y 106 (10 Zeichen = 160 px). Adresse F8 x 4, y 152. Fußzeile: alle Tasten „beenden“.

**11, 12 Aufgaben**
- Zeilen y = 19 + 23 · r. Kästchen 11 × 11 bei x 8, y + 5 (2 px Rahmen; ausgewählt: weißer Rand, schwarzer Kern 7 × 7). Text F7 x 26, y + 4, 17 Zeichen (ohne Datum 24), danach „…“.
- Fälligkeit: Kasten 42 × 13 bei x 154, y + 4, F6 x 158, y + 5.
- Fußzeile: „wählen“, REC „zurück“, „Seite n/m“.
- Leer: schlafendes Gesicht (Kreis Radius 22 bei (100, 56), geschlossene Augen, Mund, „z/Z“), „Keine Aufgaben“ F12 mittig y 92, Fußzeile REC „zurück“.

**13, 14 Einstellungen**
- Zeilen y = 20 + 27 · r, Auswahlbalken Höhe 23; „Zurück“ y + 6 mit Perforationslinie darüber (y − 6). Beschriftung F8 x 10, y + 4.
- Wertkasten rechtsbündig bis x 194, y + 3, Höhe 17, Breite = Zeichen · 8 + 10, F8 (ausgewählt invertiert). Ansagen: Schalter 28 × 14 bei x 142, y + 5 mit Griff 10 × 8, Wort „an/aus“ rechtsbündig bis x 138.
- Zurück: Pfeil nach links 18 × 2 bei x 172.

**15 Info**
- Blöcke y = 22 + 40 · i: Etikett bei y, Wert F8 bei x 4, y + 17 (höchstens 24 Zeichen).

## 5. Symbole

Akku, WLAN, Aufnahmen-Mikrofon (7 × 8), Tasten (11 × 11 und 17 × 11), Stempel (44 × 44) sind im Code (`quellen/screens.py`) als Raster oder aus Rechtecken und Linien gebaut. Kreise nur als Rasterkreise, geprüft auf dem 200-px-Raster; keine Antialiasing-Zwischenwerte.
