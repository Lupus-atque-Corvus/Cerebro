# Schwarz/Weiß-Variante: Waveshare ESP32-S3-ePaper-1.54 (ohne G)

Stand 18.12.2026, Recherche ohne das Board in der Hand. Quellen: Waveshare-Wiki `docs.waveshare.com/ESP32-S3-ePaper-1.54` (und `-1.54G` zum Vergleich), Datenblatt „1.54inch e-Paper V2“ (`files.waveshare.com/wiki/common/1.54inch_e-paper_V2_Datasheet.pdf`), Beispielcode `github.com/waveshareteam/ESP32-S3-ePaper-1.54` (02_Example/ESP-IDF/V2). Was nicht belegt ist, steht als „offen“.

## Vergleich der Boards

| Punkt | 1.54G (vorhanden) | 1.54 Schwarz/Weiß |
|---|---|---|
| Panel | GDEM0154F61H, vier Farben, SSD2681 (am Aufdruck bestätigt) | Schwarz/Weiß, 200 × 200; Controller laut Befehlstabelle des Datenblatts SSD1681-Familie (Name im Datenblatt und im Beispielcode nicht genannt, **offen**) |
| Refresh voll | 20,5 s (gemessen) | 2 s (Waveshare) |
| Refresh schnell/teilweise | schnell 12,3 s, Teilfenster ohne Zeitgewinn (gemessen) | teilweise 0,3 s (Waveshare), Teil-Refresh vorgesehen („Support partial refresh“) |
| Betriebstemperatur | 0 bis 40 °C (Firmware-Grenze) | 0 bis 50 °C (Datenblatt, Empfehlung unter 50 °C); Firmware behält 0 bis 40 °C |
| BUSY | LOW = beschäftigt | **HIGH = beschäftigt** (Datenblatt und Beispielcode) |
| Controller-Befehlssatz | SSD2681 (0x04, 0x10, 0x12 …) | 0x12 Reset, 0x01, 0x11, 0x44, 0x45, 0x4E, 0x4F, 0x24/0x26 RAM, 0x22/0x20 Update |
| OTP-Befehle, nie senden | 0x90, 0x91, 0xA2 | 0x2A (VCOM), 0x30 (Waveform), 0x36, 0x39; dazu 0x32 und 0x38 nur mit Freigabe |
| ESP32, Pins, Codec, RTC, SHTC3, SD | ESP32-S3-PICO-1-N8R8 | Pinbelegung laut Waveshare-Tabelle gleich: E-Paper GPIO6 bis 13, I²S 14, 15, 16, 38, 45, SD 39 bis 41, PA 42/46, SDA/SCL 47/48, Akku-ADC GPIO4, BAT_Control GPIO17; Version V2 mit N8R8, V1 mit 4 MB Flash und 2 MB PSRAM (**nicht austauschbar**, V1 wird nicht mehr verkauft) |
| Taster | BOOT (GPIO0), PWR (GPIO18) | BOOT (GPIO0), PWR; Schaltplan (`hardware/basis-board/README.md`) bestätigt BAT_KEY = GPIO18 auch beim S/W-Board |
| Beispielcode | Waveshare 1.54G, Treiber JD79660 (nicht unser Controller) | `epaper_driver_bsp.cpp`, ohne Lizenzdatei im Repo |

Daraus: Firmware, Tasten, Akku, Uhr, SD, Gesten und Oberfläche bleiben unverändert. Ersetzt wird nur der Anzeigetreiber. Das Gehäuse Rev H (`archiv/hardware-rev-h`) ist auf das Board und die Panelmaße des G-Panels gerechnet; ob das S/W-Panel dieselbe Außenmaße hat, ist **offen** und vor einer Bestellung zu prüfen.

## Was im Repo schon da ist

`cerebro_epd::bw::BwPanel` implementiert den Anzeige-Trait mit Fähigkeiten „voll 2 s, teilweise 0,3 s“. Der Planer der Oberfläche (`RefreshPlanner`) verlangt dann nach höchstens 5 Teil-Refreshs einen Voll-Refresh und die Oberfläche läuft ohne Änderung. Der Treiber ist nur gegen einen simulierten Port geprüft (6 Tests), nicht am Panel.

Entscheidungen im Treiber:
- Nur Befehle aus `ALLOWED_BW`; alle OTP-Befehle sind gesperrt.
- Teil-Refresh nutzt die LUT im OTP des Chips (Modus 2: 0xB9 laden, 0xCF anzeigen). Waveshare lädt dagegen eigene LUTs mit 0x32; deren Tabellen stehen in einem Repo ohne Lizenz und sind nicht übernommen. Ob der OTP-Modus 2 am Panel sauber aussieht (Geisterbilder), zeigt erst die Messung.
- Das Teilfenster ist immer das ganze Bild, beide RAMs werden vollständig geschrieben (BW neu, RED voriges Bild).
- Ohne gültige Temperatur (0 bis 40 °C) wird nicht aufgefrischt.

## Vor dem ersten Einsatz am Panel (Checkliste)

1. Aufdruck des Panels lesen und das Datenblatt dazu holen (Modell, Controller). Stimmt der Controller nicht mit der SSD1681-Befehlstabelle überein, Treiber nicht verwenden.
2. Mit dem Lesewerkzeug (`display-ident`, hier anzupassen) die Kennung lesen: Befehl 0x2E (User-ID, 10 Byte) ist rein lesend und im Datenblatt beschrieben; 0x2D (Status) ebenso. Nichts senden, was in 0x2A, 0x30, 0x36, 0x39 steht.
3. Treiber wählen: Menü, Einstellungen, „Display“ auf „SSD1681 S/W“ stellen (NVS-Schlüssel `controller` = 1), Neustart. Das Log meldet dann „Schwarz/Weiß-Panel“. Auf dem G-Board diese Einstellung nicht wählen: das G-Panel versteht einen anderen Befehlssatz. Danach die Messreihe wie in `pruefprotokolle/display-messung.md`: Voll-Refresh, 5 Teil-Refreshs, Geisterbilder prüfen, Zeiten messen.
4. Fällt die Messung gut aus, den Standard in der Firmware auf das S/W-Panel umstellen (heute: G-Panel, solange kein NVS-Eintrag besteht).

## Entscheidungshilfe

| Für das S/W-Board | Dagegen |
|---|---|
| Teil-Refresh 0,3 s statt 12 bis 20 s: Menü fühlt sich wie ein Menü an, Wartezeiten im Alltag fast weg | Keine Farben (waren ohnehin ungenutzt, Oberfläche ist Schwarz/Weiß) |
| Voll-Refresh 2 s, weniger Strom je Bild, einfachere Regeln (keine 180-s-Pausen nötig, Datenblatt nennt nur „mindestens alle 24 h auffrischen“) | Neuer Treiber ungetestet; Gehäusemaße des Panels nicht geprüft |
| Ein Controller, der in tausenden Projekten läuft | Board-Version V2 muss bestellt werden (V1 ist nicht austauschbar) |

## Gehäuse-Abgleich (18.12.2026, STEP von Waveshare gegen Datenpaket 1.54G Rev 1.1)

Das STEP des S/W-Boards (`ESP32-S3-ePaper-1.54.zip`, Stand 20250818, 48 Körper) wurde mit CadQuery eingelesen und mit dem Datenpaket des G-Boards verglichen. Gleich:

- Platine 34,0 × 47,8 mm, Dicke bis 2,5 mm mit Bauteilen.
- Steckverbinder unten (USB-C-Seite) 11,54 × 7,2 mm, FPC-Buchse 7,1 × 15,74 mm, Chip-Antenne 15,0 × 16,1 mm, Taster 4,0 × 7,6 × 5,5 mm bei Xf 30 bis 34 (BOOT und PWR, Yf 4,7 bis 12,3 und 31,6 bis 39,2 laut Bauteilliste des Datenpakets), 4 Eckbohrungen Ø 2,1 im Raster 28 × 44.

Abweichend oder zu prüfen:

- Panelkörper im STEP: 31,8 × 38,62 und 31,8 × 35,82 mm, beim G-Panel 31,8 × 37,32 mm. Ob die 38,62 mm eine Flexleitung einschließen, ist aus dem Modell nicht eindeutig.
- Abstand Panel-Vorderkante bis Platinenvorderseite im STEP rund 3,0 mm, im Datenpaket des G-Boards 3,5 mm. Das wäre etwa 0,5 mm flacher; das Sichtfenster (Luft 0,2 zur Displayfront) und die Fensterscheibe brauchen den echten Wert.
- Lage der aktiven Fläche zum Sichtfenster (27,8 × 27,8 bei Xf 17,0 / Yf 26,2): am echten Panel nachmessen.

Folge: Das Gehäuse passt nach den Außenmaßen der Platine unverändert. Vor dem Druck am gelieferten Board messen: Panelvorderkante bis Platine, aktive Fläche (Kante links, unten, Breite, Höhe), Höhe des Panels über der Platine. Die Rev-H-Prüfskripte (`checkH*.py`) rechnen noch gegen das G-Datenpaket.
