# Display: GDEY029T94 mit SSD1680

Stand 22.12.2026. Good Display GDEY029T94, 2,9 Zoll, 128 × 296 Pixel hochkant, Schwarz/Weiß, Controller SSD1680. **Am Panel ist noch nichts geprüft**; der Treiber `cerebro_epd::bw` läuft bisher nur gegen einen simulierten Port. Ersetzt die frühere Fassung zum Waveshare-Panel mit 1,54 Zoll (abbestellt).

Quellen: **[P]** Datenblatt GDEY029T94 (Good Display, 37 Seiten), **[C]** Datenblatt SSD1680 Rev 0.14 (Solomon Systech), **[B]** Beispielcode von Good Display für dieses Panel (nur Werte verglichen, nichts übernommen; ohne Lizenz, nicht im Repository).

## Kenndaten

| Punkt | Wert | Quelle |
|---|---|---|
| Fläche | 29,056 × 66,896 mm, Pixel 0,227 × 0,226 mm | P S. 6 |
| Refresh bei 25 °C | voll 3 s, schnell 1,5 s, teilweise 0,3 s | P S. 10 |
| Voll-Refresh dazwischen | nach 5 schnellen oder teilweisen | P S. 10 |
| Temperatur | 0 bis 50 °C; die Firmware bleibt bei 0 bis 40 °C | P S. 9 |
| Versorgung | 2,2 bis 3,7 V; Eingänge höchstens VCI + 0,5 V | P S. 9, 10 |
| BUSY | **HIGH = beschäftigt**, umgekehrt zum SSD2681 | P S. 9 |
| SPI | 4 Leitungen (BS1 LOW), schreiben bis 20 MHz, lesen höchstens 2,5 MHz | P S. 9, C S. 42 |
| Ruhestrom | Deep-Sleep typ. 1 µA, höchstens 5 µA | P S. 10 |

## Was der Treiber tut

1. Versorgung an, 25 ms, Reset 10 ms LOW, auf BUSY LOW warten, 0x12 (SW-Reset).
2. 0x01 mit 296 Zeilen, 0x11 mit 0x03, 0x44 Spalte 0 bis 15, 0x45 Zeile 0 bis 295, 0x3C Rand (0x05 voll, 0x80 teilweise), 0x21 mit 0x00 0x80, 0x18 mit 0x80 (interner Temperatursensor).
3. Neues Bild nach 0x24, bei Teil-Refresh das vorige nach 0x26, sonst auch das neue.
4. 0x22 mit 0xF7 (voll, Modus 1) oder 0xFF (teilweise, Modus 2), dann 0x20. Beide Werte laden Temperatur und Werks-LUT, zeigen an und schalten den Analogteil ab (P S. 19).
5. 0x10 mit 0x01 (Deep-Sleep), Versorgung aus, RST, D/C und CS auf LOW. SCLK und SDI liegen im Leerlauf schon LOW. Sonst flösse Strom in das stromlose Panel.

- **Nur Befehle aus der Positivliste** `ALLOWED_BW`. Nie gesendet werden die OTP-Befehle 0x08, 0x2A, 0x30, 0x36, 0x39 und das Laden einer LUT (0x32); ein Test hält das fest. OTP lässt sich auch mit intern erzeugter Spannung schreiben.
- **Kein schneller Modus.** Das Datenblatt nennt nur die Zeit von 1,5 s, nicht die Befehlsfolge. Der Beispielcode täuscht dafür dem Chip eine feste Temperatur vor (0x1A). Der Teil-Refresh ist schneller und flackert nicht.
- **Teil-Refresh** immer über das ganze Bild. Der `RefreshPlanner` verlangt nach 5 in Folge einen vollen. Nach dem Start und nach jedem Fehler ist der erste Refresh voll.
- **Falsches oder fehlendes Panel:** Beim alten SSD2681 ist BUSY nach dem Reset HIGH; der Treiber wartet 60 s, sendet keinen Befehl und schaltet ab. Umgekehrt wartet der alte Treiber am neuen Panel ebenso. Fehlt das Panel, hält der interne Pull-down BUSY auf LOW; geht BUSY nach 0x20 nicht hoch, meldet der Treiber `NoPanel`.

## RAM-Versatz und Lage

**X-Versatz 0, am Panel bestätigen.** Der SSD1680 hat 176 Quellen und ein RAM von 176 × 296 Bit (C S. 13), das Panel nutzt 128 davon. Mit 0x21, zweites Byte 0x80, sind die Quellen S8 bis S167 aktiv (P S. 19). Welche davon angeschlossen sind, nennt das Datenblatt nicht. Der Beispielcode setzt genau diesen Wert und schreibt ab Spalte 0 bis 15. Ist das Bild am Panel um 8 Pixel verschoben, liegt es hier.

**Nicht gespiegelt mit 0x11 = 0x03.** Der Beispielcode schreibt die Zeilen von 295 abwärts, und seine Testbilder sind dafür gespiegelt abgelegt. Aufwärts geschrieben (X und Y steigend) erscheint ein normales Bild also richtig herum.

**Oben und unten, am Panel bestätigen.** Laut Zeichnung (P S. 7) sitzt die Flexleitung an einer kurzen Seite, die 296 Zeilen laufen von dort zur anderen kurzen Seite. Ob Zeile 0 an der Flexleitung liegt, steht nicht darin. Der Treiber nimmt es an: Im Gerät liegt die Flexleitung oben. Steht das Bild kopf, hilft sofort die Einstellung „Drehung“ (180°); danach in `pack_bw` die Bytes rückwärts und je Byte die Bits gespiegelt schreiben, damit 0° wieder die richtige Lage ist. Andere Drehungen gibt es nicht.

## Wahl des Panels

Ohne Eintrag im NVS gilt das neue Panel. Das alte Farbpanel (SSD2681) bleibt wählbar: Menü, Einstellungen, „Display“ auf „SSD2681“ (NVS `controller` = 0), dann Neustart. Es zeigt nur den oberen Teil der Oberfläche, 128 × 200 Pixel in der Mitte. Sein Treiber und die Messbefehle fallen mit Rev K weg, sobald das neue Panel am Board läuft.

Die Messbefehle `display-messung` und `display-ident` senden den Befehlssatz des SSD2681. Sie laufen nur, wenn das alte Panel ausdrücklich gewählt ist.

**Ein Gerät mit altem Panel** zeigt nach dem Update nichts Neues, bis „SSD2681“ gewählt ist. Ohne Bild geht das über die Konsole mit den virtuellen Tasten.

## Erster Einsatz am Panel

1. Firmware flashen, **bevor** das neue Panel angesteckt wird. Panel nur stromlos wechseln (USB und Akku ab).
2. Aufdruck lesen: GDEY029T94. Sonst nicht anstecken.
3. Stromlos prüfen: Flexleitung neben die alte legen (Kontaktseite, Pin 1, Breite 12,5 mm, Dicke 0,3 mm). R55 messen (Soll 3 Ω), Aufdruck von L9 lesen (Soll 47 µH). Durchgang an J10: Pin 8 und 17 zu GND, Pin 15 zu Pin 16. Weicht etwas ab, nicht anstecken.
4. Einschalten und das Log lesen: „Anzeige: GDEY029T94 (SSD1680 …)“, dann „fertig nach … ms“. Erwartet sind rund 3 s, nicht 60 s (`BusyTimeout`) und nicht `NoPanel`.
5. Lage, Spiegelung und Versatz am Startbildschirm prüfen: Die Stanzkerben berühren beide Ränder, die Tastenreiter enden am rechten Rand.
6. Fünf Teil-Refreshs im Menü, dann den vollen: Zeiten messen, Geisterbilder ansehen.
7. VGH (J10 Pin 21) und VGL (Pin 23) beim ersten Voll-Refresh messen, Richtwert VGH rund 20 V (C S. 41, ohne Last). Die Ladungspumpe des Boards weicht von der Schaltung im Datenblatt ab (P S. 29).
8. Pegel von RST, D/C, CS, SCLK und SDI nach dem Refresh messen: alle LOW.
