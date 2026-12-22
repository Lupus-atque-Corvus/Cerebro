# Cerebro Geräte-Oberfläche: Maßblatt (Entwurf 1, hochkant, Stand 22.12.2026)

Alle Maße in Pixeln, Ursprung oben links, 128 × 296, 1 Bit. Ein Pixel misst rund 0,23 mm. Umgesetzt in `software/cerebro-core/src/ui/render.rs`, Bilder in `docs/software/ui/`. Schriften siehe `SCHRIFTLISTE.md`. Kürzel: F6 = 6×10, F7 = 7×13, F8 = 8×16, F12 = 12×24, F16 = 16×32. `x, y` ist immer die linke obere Ecke der Zeichenzelle. Die Bilder in `soll/` zeigen den früheren Entwurf für 200 × 200 und gelten nur noch für den Stil.

## 1. Gestaltungsprinzip „Etikett auf Perforation“

- Rand links und rechts 4 px, Inhalt x 4 bis 123 (120 px: 17 Zeichen F7, 15 F8, 10 F12).
- Jeder Bildschirm ist ein Zettel: oben und unten eine **Perforationslinie** (2 px dick, 4 px Strich, 4 px Lücke, x 8 bis 119) mit **Stanzkerben** an beiden Rändern (Kreisrand, Radius 5, 1 px, Mittelpunkt x 0 und x 127).
- Gruppen beginnen mit einem **Etikett**: invertierte Fläche, F6, innen 3 px links und rechts, Höhe 12. Rechts davon läuft eine fein gepunktete Linie (2 px, 2 an, 2 aus) bis zum Tastenhinweis oder bis x 123.
- **Tastenreiter** sitzen am rechten Rand auf Höhe der Gerätetaste, nach rechts offen, 11 px hoch: HOCH und RUNTER 12 px breit mit Dreieck, REC 18 px breit mit Punkt. Links davon steht die Wirkung als Wort (F6, bei der Aufnahme F8).
- Auswahl: invertierter Balken x 1 bis 126, Ecken mit Radius 3 gerundet.
- Zustand nie nur über Schwarz oder Weiß: REC, PAUSE, an und aus stehen als Wort, WLAN ohne Verbindung mit Kreuz.

## 2. Tastenhöhen

Die sichtbare Fläche beginnt 15,5 mm unter der Geräteoberkante, ein Pixel ist 0,226 mm hoch: Zeile = (Tastenmitte − 15,5 mm) / 0,226 mm.

| Taste | Mitte unter der Oberkante | Zeile | Konstante |
|---|---|---|---|
| HOCH | 17 mm | 7 | `KEY_UP_Y` |
| RUNTER | 30 mm | 64 | `KEY_DOWN_Y` |
| REC | 55 mm | 175 | `KEY_REC_Y` |

## 3. Zonen

| Zone | y von bis | Inhalt |
|---|---|---|
| Kopf | 0 bis 15 | Akku links, Hinweis für HOCH rechts |
| Perforation oben | 18 bis 19 | Kerben Mitte y 19 |
| Feld 1 | 22 bis 57 | Titel, Datum oder Banner |
| Trennzeile RUNTER | 58 bis 69 | Etikett links, Hinweis rechts |
| Feld 2 | 72 bis 167 | Inhalt |
| Trennzeile REC | 169 bis 180 | Etikett links, Hinweis rechts |
| Feld 3 | 183 bis 278 | Inhalt |
| Perforation unten | 281 bis 282 | Kerben Mitte y 282 |
| Statuszeile | 285 bis 294 | WLAN, wartende Aufnahmen, Stand |

## 4. Rahmen (alle Bildschirme)

| Element | Position | Maß |
|---|---|---|
| Akku | x 4, y 3 | Rahmen 15 × 8 (1 px), Nippel 2 × 4 bei x 19, Füllung innen 11 px breit nach Prozent; ohne Messung leer |
| Prozent | x 24, y 3, F6 | „76%“, ohne Messung „--“ |
| WLAN | x 7, y 285 | 11 × 8: vier Balken; ohne Verbindung zwei Balken und ein Kreuz |
| Aufnahmen | Symbol x 21, y 285 (7 × 8), Zahl x 30, F6 | nur bei Anzahl > 0, ab 100 „99+“ |
| Stand | rechtsbündig bis x 120, y 285, F6 | „Stand HH:MM“; ohne gestellte Uhr entfällt er |

## 5. Bildschirme

**01, 02, 16, 19 Start**
- Kalenderblatt: schwarz x 4, y 25, 36 × 28; zwei Ringlöcher 3 × 3 bei (10, 26) und (31, 26); Tageszahl F12 weiß, Mitte x 22, y 29. Ohne Uhr „--“.
- Wochentag x 44, y 24, F8. Monat x 44, y 40, F7. Ohne Uhr stattdessen „Uhr nicht gestellt“ in F8 auf zwei Zeilen.
- Trennzeile RUNTER: Etikett „TERMIN HH:MM“, „AUFGABE HH:MM“ oder „ALS NÄCHSTES“, Hinweis „Menü“. Text ab y 75, F8, Zeilenabstand 18, höchstens 5 Zeilen. Leer: „Nichts geplant“.
- Trennzeile REC: Etikett BRIEFING, Hinweis „Aufnahme“. Text ab y 184, F7, Zeilenabstand 13, höchstens 7 Zeilen. Leer: „Noch kein Briefing“.
- HOCH: „Briefing“.
- 16: Puffer um 180° gedreht.

**03, 04 Menü**
- Titel x 4, y 27, F12. Trennzeile RUNTER: Etikett „Seite n/m“, Hinweis „wählen“. Trennzeile REC: Hinweis „Aufnahme“ auf einem Plugin, sonst „öffnen“.
- Acht Zeilen je Seite, vier je Feld: y = 72 + 24 · r und y = 183 + 24 · r (r = 0 bis 3), Balken 22 hoch. Text x 4, y + 3, F8, höchstens 15 Zeichen, danach „…“.
- Standard-Plugin: Stern 9 × 9 bei x 115, y + 6; der Text hat dann 13 Zeichen.

**05, 06, 20 Aufnahme**
- Hinweise in F8: HOCH „Marker“, RUNTER „Pause“ oder „fortsetzen“, REC „speichern“.
- Banner x 4, y 25, 120 × 31. REC: schwarz; weißer Punkt Radius 8 mit weißem Ring Radius 13 (2 px), Mittelpunkt (27, 40); „REC“ F16 weiß, x 54, y 24, doppelt gedruckt (fett).
- PAUSE: Banner nur Umriss (2 px), zwei Balken 6 × 19 bei x 12 und x 22, y 31; „PAUSE“ F16, x 36, y 24, fett.
- Plugin-Name ab y 78: F12 auf höchstens 2 Zeilen; bei Wörtern über 10 Zeichen oder mehr Text F8 auf höchstens 3 Zeilen. 4 px darunter „seit“ in F8 und die Uhrzeit in F12.
- Tonwelle als Bild: 15 Balken 4 px breit, Abstand 8, ab x 6, mittig auf y 230, höchstens 70 hoch; bei Pause 2 hoch.
- Einmal gezeichnet, kein Zähler.

**07 bis 10 Meldungen**
- Stempel: Mittelpunkt (64, 74), Radius 21. Gesichert: Ring 3 px mit Haken. Fehler: schwarze Scheibe mit weißem Ausrufezeichen. Sync: Ring mit Lücke und Pfeilspitze. WLAN und Web-Ansicht: Ring mit Funkfächer (3 Bögen, 3 px) und Punkt.
- Titel F12, mittig, y 108, höchstens 2 Zeilen. Satz F7, mittig, ab y 189, Zeilenabstand 14, höchstens 6 Zeilen.
- Alle drei Reiter, das Wort „zum Start“ nur bei REC.

**17 WLAN-Zugang, 18 Web-Ansicht**
- Titel F8 x 4, y 31. Alle Hinweise „beenden“.
- 17: Etikett NETZ, Name F12 ab y 76. Etikett PASSWORT, Rahmen 2 px x 4, y 184, 120 × 70, Passwort F16 in zwei Zeilen zu 5 Zeichen, y 187. Adresse F8 x 4, y 260.
- 18: Etikett ADRESSE, Name F12 ab y 76, darunter mit 8 px Abstand die IP-Adresse in F8. Etikett PIN, Rahmen 2 px x 4, y 189, 120 × 40, PIN F16 mittig, y 193.

**11, 12 Aufgaben**
- Titel und Trennzeilen wie im Menü, REC „zurück“. Vier Aufgaben je Seite, zwei je Feld, Zeilenhöhe 48, Balken 46 hoch.
- Kästchen 11 × 11 bei x 4, y + 5 (2 px Rahmen; ausgewählt weiß mit schwarzem Kern 7 × 7). Text F7 x 19, y + 3, 15 Zeichen, Zeilenabstand 13: zwei Zeilen mit Fälligkeit, sonst drei. Fälligkeit „TT.MM.“ F7 rechtsbündig bis x 124, y + 31.
- Leer: schlafendes Gesicht (Kreis Radius 22 bei (64, 74), geschlossene Augen, Mund, „z/Z“ rechts darüber), „Keine Aufgaben“ F12 mittig y 108, nur REC „zurück“.

**13, 14 Einstellungen**
- Titel F8 x 4, y 31. HOCH und RUNTER „wählen“, REC „umschalten“, auf „Zurück“ „zurück“.
- Feld 2: Drehung y 72, Einschalter y 96 (zweizeilig), Ansagen y 144. Feld 3: Display y 183 (zweizeilig), Zurück y 237 mit Perforationslinie 5 px darüber. Balken 22 hoch, zweizeilig 46. Beschriftung F8 x 6, y + 3.
- Wertkasten rechtsbündig bis x 122, 17 hoch, Breite = Zeichen · 8 + 10, F8 (ausgewählt invertiert); zweizeilig in der unteren Zeile. Ansagen: Schalter 28 × 14 bei x 94 mit Griff 10 × 8, das Wort „an“ oder „aus“ davor.
- Zurück: Pfeil nach links 18 × 2 bei x 104.

**15 Info**
- Titel F12 x 4, y 27. Hinweise „zurück“.
- FIRMWARE auf der Trennzeile RUNTER, Wert F8 y 76. SPEICHER FREI y 124, Wert y 140. IP-ADRESSE auf der Trennzeile REC, Wert y 187. HOST y 220, Wert ab y 236 auf höchstens zwei Zeilen.

## 6. Symbole

Akku, WLAN (11 × 8), Mikrofon (7 × 8), Stern (9 × 9), Tastenreiter und Stempel (43 × 43) sind in `render.rs` als Raster oder aus Rechtecken und Linien gebaut. Kreise nur als Rasterkreise, keine Zwischentöne.
