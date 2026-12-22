# Display: Auswertung der Unterlagen zum SSD2681

**Altes Panel.** Nachfolger ist das GDEY029T94 (`display-gdey029t94.md`). Der Treiber fällt mit Rev K weg, sobald das neue Panel am Board läuft.

Stand 17.12.2026. Verbaut ist laut Aufdruck das Panel GDEM0154F61H von Good Display (200 × 200, Schwarz/Weiß/Gelb/Rot) mit dem Controller SSD2681, bestätigt von Traum am 12.12.2026. Das Waveshare-Datenblatt des Boards nennt dagegen den JD79660AA. Diese Datei fasst zusammen, was die Unterlagen zum SSD2681 sagen und was davon für Treiber und Messreihe (Auftrag Display, Teil 1 und 3) gilt.

Alle Angaben stammen aus den Quellen am Ende. Texte und Abbildungen der Herstellerdokumente stehen nicht im Repository, sie sind nur verlinkt. Was nur am Board zu klären ist, steht unter „Offen“.

## Wichtigste Ergebnisse

- **Keine ladbare LUT.** Der SSD2681 hat keinen dokumentierten Befehl, eine LUT zu schreiben oder zu lesen. Die Befehlstabelle kennt keine Register 0x20 bis 0x2x. Die Werks-Waveform liegt als „Compressed LUT“ im 4-KB-MTP. Der Chip lädt sie beim Reset, solange PSR B[7] LUT_EN=0 ist. Ihr Format ist nicht dokumentiert. Teil 3 des Auftrags ruht deshalb, die Anfrage an den Hersteller steht in `display/anfrage-good-display.md`.
- **Die Waveshare-Init passt nicht.** Die ESP-IDF-Komponente `waveshare/epaper_1in54g` und das Waveshare-Beispiel V1 senden JD79660-Befehle (zum Beispiel 0x4D, BTST mit 7 Byte, PSR 0F/29, PLL 08). Am verbauten Panel dürfen sie nicht gesendet werden.
- **Herstellersequenz für das F61H.** Good Display betreibt das Panel mit wenigen Befehlen und lässt sonst die Reset-Werte stehen. Byte-gleich findet sich dieselbe Folge bei Waveshare, lizenzklar (MIT-Text im Dateikopf) in `epd1in54g_V2.py`; `EPD_1in54g_V2.cpp` enthält sie ohne Lizenztext.
- **BUSY ist aktiv LOW.** LOW heißt beschäftigt, HIGH heißt bereit. Bei LOW nimmt der Chip keine Befehle an.
- **Teilfenster vorhanden, ohne Zeitgewinn.** 0x83 PTLW wirkt (9 Byte), der Refresh dauert aber 20,55 s wie ein Voll-Refresh. Der Hersteller wirbt nur mit Voll-Refresh (20 s) und schnellem Modus (12 s).

## Schnittstelle und Pegel

| Punkt | Angabe | Quelle |
|---|---|---|
| SPI | 4-Draht, 8 Bit, MSB zuerst, Übernahme an der steigenden Flanke; D/C=0 Befehl, D/C=1 Daten; höchstens 20 MHz (Beispielcode 10 MHz, Mode 0) | SSD2681 S. 5, 9–10; Spec S. 8 |
| BUSY_N | LOW = beschäftigt; LOW während PON, POF, DRF, AUTO, TSC und weiteren Befehlen; keine Zeitgrenze angegeben (Waveshare wartet bis 35 s) | SSD2681 S. 7, 12; Spec S. 8 Note 5-4 |
| Versorgung GPIO6 | LOW = Panel an (Board-Eigenschaft, Waveshare-Code); VDD mindestens 20 ms vor Betrieb | Waveshare `board_power_bsp.cpp`; SSD2681 S. 28 |
| Reset | Hersteller und Waveshare V2 50 ms LOW, 50 ms HIGH; JD79660-Varianten (Waveshare V1, Komponente, ESPHome) 2 ms; IDF-Beispiel des Boards 20 ms | Beispielcode Good Display; `EPD_1in54g_V2.cpp`; `epaper_1in54g.c`; ESPHome `epaper_spi_jd79660.h` |
| Pixelformat | 2 Bit je Pixel, 4 Pixel je Byte, erstes Pixel in D7:D6, 50 Byte je Zeile, 10 000 Byte je Bild | SSD2681 S. 10, 11, 18 |
| Farben | 00 Schwarz, 01 Weiß, 10 Gelb, 11 Rot; belegt nur durch den Beispielcode, das Datenblatt nennt Gray 0 bis 3 | Beispielcode `Display_EPD_W21.h` |
| Deep Sleep | 0x07 mit Prüfcode 0xA5; aufwecken nur per Hardware-Reset; RAM geht verloren; typisch 0,4 µA | SSD2681 S. 18, 28, 30; Spec S. 10, 20 |
| Refresh-Zeit | Produktseite 20 s voll, 12 s schnell (25 °C); Spec Tab. 6.2 22 s bei 23 °C; epdsi am Board 20,6 s und 12,3 s | Produktseite; Spec; epdsi |

## Befehlsfolgen des Herstellers

Voll-Refresh (Spezifikation F61H, Abschnitt 10.2, und Beispielcode):

1. Versorgung an, mindestens 20 ms warten, Reset (der Hersteller wartet danach fest 50 ms; Cerebro wartet zusätzlich auf BUSY HIGH, als eigene Vorsicht)
2. `E9 01` (nicht dokumentiert, Herstellervorgabe)
3. `04` PON, BUSY abwarten
4. `10` DTM, danach 10 000 Byte Bilddaten
5. `12 00` DRF, BUSY abwarten (hier misst Teil 1)
6. `02 00` POF, BUSY abwarten
7. `07 A5` DSLP

Schneller Modus (Beispielcode `EPD_init_Fast()`, byte-gleich in Waveshare V2):

`E9 01`, `EF 01`, `F6 24`, `EF 00`, `E0 02`, `E6 5C`, `A5` ohne Daten, BUSY abwarten, `04`, BUSY abwarten. Danach wie oben ab Schritt 4.

Dokumentiert sind davon nur E0 (CCSET) und E6 (TSSET). Der Modus täuscht eine feste Temperatur vor, er gehört deshalb nur in den Raumtemperaturbereich. E9, EF, F6 und das nackte A5 sind nicht dokumentiert. Traum hat sie am 17.12.2026 freigegeben, genau in dieser Folge.

## Abgleich mit den JD79660-Sequenzen

| Befehl | Kommt vor in | Ergebnis |
|---|---|---|
| 0x4D 0x78 | Waveshare-Komponente, Waveshare V1, ESPHome | gibt es beim SSD2681 nicht; nie senden |
| 0x00 PSR 0F 29 | Waveshare-Komponente, ESPHome | andere Wirkung als der Werksdefault; der Hersteller sendet PSR nicht |
| 0x06 BTST mit 7 Byte | Waveshare-Komponente, ESPHome | SSD2681 erwartet 4 Byte; nie senden |
| 0x30 PLL 08 | Waveshare-Komponente, ESPHome | dokumentiert, ändert aber die Bildrate; der Hersteller sendet ihn nicht |
| 0x50 CDI 37, 0x61 TRES | Waveshare-Komponente, ESPHome | dokumentiert; nicht nötig, Reset-Werte passen |
| 0xE9 01 | alle Herstellersequenzen | nicht dokumentiert, Herstellervorgabe |
| 0xE0 02, 0xE6 | schnelle Modi | JD79660 sendet E6 5D nach PON, F61H sendet E6 5C vor PON |
| 0xA5 | schnelle Modi | JD79660 mit Datenbyte 00, F61H ohne Daten; das Datenbyte nie senden |
| 0xEF, 0xF6 | nur F61H | nicht dokumentiert |
| 0x04, 0x10, 0x12, 0x02, 0x07 | alle | gleich |

## Befehle, die nie gesendet werden

| Befehl | Grund | Quelle |
|---|---|---|
| 0x90 PGM | schaltet den MTP-Programmiermodus ein | SSD2681 S. 12, 23 |
| 0x91 APG | programmiert das MTP; irreversibel, zerstört die Werks-Waveform | SSD2681 S. 12, 23 |
| 0xA2 PGM_CFG | Konfiguration der MTP-Programmierung | SSD2681 S. 12, 24 |
| 0x80 AMV, 0x82 VDCS mit MTP_VCM | betreffen VCOM-Werte im MTP | SSD2681 S. 10, 12, 22–23 |
| 0x00 PSR mit A[0]=0 oder B[7] LUT_EN=1 | Soft-Reset aller Register bzw. keine Werks-LUT, ohne Weg, eine andere zu laden | SSD2681 S. 13–14 |
| JD79660-Befehle (siehe Abgleich) | gehören zu einem anderen Controller | Waveshare-Datenblatt; SSD2681 Tab. 7-1 |
| nicht dokumentierte Opcodes | „Reserve usage“, Funktion unbekannt; Ausnahme nur E9, EF, F6 und A5 wie in der Herstellerfolge, nach OK von Traum | SSD2681 S. 12 Note 4 |

0x92 RMTP, 0xA3 und 0xA4 sind reine Lesebefehle für den MTP-Bereich. Traum hat sie am 17.12.2026 ausschließlich für eine lesende Sicherung freigegeben.

## Teilfenster 0x83 PTLW

Parameter HRST, HRED, VRST, VRED und PMODE, Reset-Werte 00, C7, 00, C7, 00. Befehlstabelle (S. 12) und Bitspalte der Beschreibung (S. 23) zeigen 9 Byte (je ein Nullbyte vor jeder Adresse); die Parameternamen A bis E lassen nur 5 erwarten. Am Board geklärt am 17.12.2026: Es sind 9 Byte, mit 5 Byte wird das Fenster ignoriert. DTM nimmt bei PMODE=1 sowohl das ganze Bild als auch nur die Fensterdaten an. Das Teil-Update ist nicht schneller als ein Voll-Refresh (20,55 s), siehe `pruefprotokolle/display-messung.md`. Die Usage Guidelines von Good Display verlangen nach höchstens 5 Teil-Updates ein Voll-Update.

## Lizenzen

| Quelle | Lizenz | Für Cerebro (CC BY-NC 4.0) |
|---|---|---|
| Beispielcode Good Display A32-GDEM0154F61H | keine Angabe | nicht übernehmen, nur als Referenz für die Befehlsfolge |
| SSD2681-Datenblatt, Spec GDEM0154F61H | keine Angabe | Fakten nutzbar, nur verlinken |
| Waveshare-Komponente `epaper_1in54g` | MIT | nutzbar mit Hinweis in NOTICE.md; inhaltlich JD79660 |
| Waveshare `epd1in54g_V2.py` | MIT (Text im Dateikopf) | nutzbar mit Hinweis; lizenzklarer Beleg der F61H-Folge |
| Waveshare `EPD_1in54g_V2.cpp` | kein Lizenztext in der Datei | nur Referenz |
| ESPHome `jd79660.py` | MIT | rechtlich nutzbar, inhaltlich JD79660 |
| ESPHome `epaper_spi_jd79660.cpp/.h` | GPLv3 | nur gelesen, nicht übernehmen |
| GxEPD2 `GxEPD2_154c_GDEM0154F51H` | GPLv3 | nur Referenz |
| epdsi `ssd2681.rs` (Rust) | MIT oder Apache-2.0 | nutzbar mit Hinweis; als Crate eine neue Abhängigkeit (Rückfrage nach CLAUDE.md) |

## Offen

Am Board:
- Pegel von BUSY an GPIO8 und Pegel von GPIO6, mit dem die Versorgung einschaltet.
- (erledigt 17.12.2026) Reset-Pulsbreite: 50, 20 und 2 ms funktionieren am Board, es schaltet bei keiner ab (`pruefprotokolle/display-messung.md`).
- Farbzuordnung mit Vollflächen.
- Refresh-Zeiten bei Raumtemperatur.
- (erledigt 17.12.2026) GPIO13 ist lesbar, REV liefert `48 01 01`. Das MTP ist gesichert (`waveform/werk-mtp.bin`).
- (erledigt) 0x83 PTLW: Fenster funktioniert, aber ohne Zeitgewinn, siehe `pruefprotokolle/display-messung.md`.

Entschieden von Traum am 17.12.2026:
- 0xE9 01 und für den schnellen Modus EF, F6 und das nackte A5 dürfen gesendet werden, genau in der Folge des Herstellers.
- Zeitgrenze für BUSY: 60 s. Danach bricht der Treiber ab und schaltet das Panel stromlos.
- Eigener Treiber nach Datenblatt, kein Crate. Die Herkunft der Bytefolge steht in NOTICE.md.
- Das MTP darf rein lesend gesichert werden, nur mit 0x92, 0xA3 und 0xA4, sofern GPIO13 lesbar ist.

Noch offen bei Traum: ob die Anfrage an Good Display abgeschickt wird.

## Quellen

- Good Display, Produktseite GDEM0154F61H: https://www.good-display.com/product/555.html. Die Downloads dort verlangen einen Referer von good-display.com.
- SSD2681 Advance Information Rev 1.0, Oktober 2025: https://v4.cecdn.yun300.cn/100001_1909185148/SSD2681.pdf
- GDEM0154F61H Product Specifications Rev 1.0, 15.05.2026: https://v4.cecdn.yun300.cn/100001_1909185148/GDEM0154F61H.pdf
- Beispielcode A32-GDEM0154F61H, Stand 13.05.2026: https://v4.cecdn.yun300.cn/100001_1909185148/A32-GDEM0154F61H.rar
- Good Display, ePaper Display Usage Guidelines: https://v4.cecdn.yun300.cn/100001_1909185148/ePaper%20Display%20Usage%20Guidelines.pdf
- Waveshare, Datenblatt 1.54inch e-Paper (G): https://files.waveshare.com/wiki/ESP32-S3-ePaper-1.54G/1.54inch_e-Paper_G.pdf
- Waveshare-Komponente `epaper_1in54g`: https://components.espressif.com/components/waveshare/epaper_1in54g, Quelltext https://github.com/waveshareteam/Waveshare-ESP32-components/tree/c98841fb730c1b9e50f86391d149c872541d0919/display/epaper/epaper_1in54g
- Waveshare-Beispiele für das Board: https://github.com/waveshareteam/ESP32-S3-ePaper-1.54G/tree/a92097f203643f58797d9a1e64cd4dcb98a1de65/Example
- Waveshare `EPD_1in54g.cpp` (V1), `EPD_1in54g_V2.cpp` und `epd1in54g_V2.py` (alle im selben Ordner): https://github.com/waveshare/e-Paper/tree/d28b3c4cfc78eef1c6cd6e6e3013654e449d2864/E-paper_Separate_Program/1in54_e-Paper_G
- ESPHome `jd79660.py` und `epaper_spi_jd79660.cpp/.h`: https://github.com/esphome/esphome/blob/5bfb7e5ed4fdf3824e0d42d811d863627b141091/esphome/components/epaper_spi/models/jd79660.py
- GxEPD2: https://github.com/ZinggJM/GxEPD2/blob/de82887e77a78528ea386e68bba2cb0291d2c319/src/epd4c/GxEPD2_154c_GDEM0154F51H.cpp
- epdsi `ssd2681.rs`: https://github.com/melastmohican/epdsi/blob/9aeb2e1412bd836a4d36209bdacf161b89f2833e/src/controllers/ssd2681.rs
- Waveshare-Wiki zum Board: https://docs.waveshare.com/ESP32-S3-ePaper-1.54G
