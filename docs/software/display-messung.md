# Display-Messung (Auftrag Display, Teil 1)

Stand 17.12.2026. Panel GDEM0154F61H mit SSD2681 am Waveshare ESP32-S3-ePaper-1.54G, Treiber `software/cerebro-epd`, Messreihe in `software/firmware/src/display_messung.rs` (Feature `display-messung`). Gemessen ist die Zeit von gesendetem DRF (0x12) bis BUSY HIGH. Die Temperatur kommt vom SHTC3 unmittelbar vor dem Refresh. Zwischen zwei Refreshs lagen mindestens 180 s, Temperaturgrenze 15 bis 35 °C.

Stand dieses Berichts: Varianten 1 bis 3 und die Boardprüfungen sind erledigt. Variante 4 (Teilfenster PTLW) steht noch aus, siehe „Offen“.

## Ergebnis

| Variante | Modus | Dauer (DRF bis BUSY HIGH) | Temperatur | Sichtprüfung (Traum) |
|---|---|---|---|---|
| 1 Vier Farben | Voll | 20,55 / 20,55 / 20,54 s | 27,6 / 28,2 / 28,6 °C | Farben richtig, keine Geisterbilder |
| 2 Schwarz/Weiß | Voll | 20,54 / 20,54 / 20,54 s | 29,6 / 30,2 / 30,0 °C | sauber; bei Lauf 1 Geisterbilder nicht ausdrücklich genannt |
| 3 Schnell | Schnell | 12,31 / 12,31 / 12,32 s | 29,0 / 27,9 / 27,3 °C | sauber, keine Geisterbilder |
| Kontrolle nach 3 | Voll, ganz weiß | 20,55 s | 27,1 °C | komplett weiß, nichts steht mehr |

- Schwarz/Weiß ist im Voll-Refresh nicht schneller als vier Farben.
- Der schnelle Modus spart rund 8,2 s je Bildwechsel (12,3 s statt 20,5 s) und blieb nach drei Läufen ohne sichtbare Geisterbilder. Die Regel „nach höchstens 5 schnellen Refreshs ein Voll-Refresh“ gilt weiter; mehr als 3 schnelle in Folge wurden nicht geprüft.
- Standard für die Oberfläche: Der schnelle Modus ist der Kandidat. Die Entscheidung fällt nach Variante 4.
- Ausreißer: keine. Alle 16 Refreshs endeten mit BUSY HIGH, kein Timeout.

Frühere Reihe (selbstlaufend, 6 Messungen, ohne Einzelbeschreibung, dann gestoppt): Varianten 1 und 2 mit 20,55 / 20,55 / 20,55 s und 20,55 / 20,55 / 20,55 s bei 26,8 bis 27,6 °C, übereinstimmend mit den Werten oben. Traum sah danach das Schachbrett ohne Auffälligkeit.

## Am Board geklärt

| Punkt | Ergebnis |
|---|---|
| BUSY (GPIO8) | LOW, solange der Controller arbeitet; HIGH direkt nach dem Reset und nach jedem Refresh. In jeder Messung fiel BUSY nach DRF auf LOW. |
| BUSY bei abgeschalteter Versorgung | schwebend: einmal LOW, einmal HIGH gelesen. Ohne Aussage; der Treiber wertet den Pegel nur bei eingeschaltetem Panel. |
| Versorgung (GPIO6) | LOW = Panel an (das Panel antwortete nur dann). |
| Reset | 50 ms LOW, 50 ms HIGH wie der Hersteller. Das Board schaltete dabei nicht ab; BUSY war sofort HIGH. 2 ms und 20 ms wurden nicht getestet. |
| Farbzuordnung | 00 Schwarz, 01 Weiß, 10 Gelb, 11 Rot bestätigt mit Vollflächen (vier Streifen, drei Läufe, Streifen rotiert). |
| Undokumentierte Befehle | E9 01 (alle Läufe) sowie EF, F6 und das nackte A5 (schnelle Läufe) wurden in der Folge des Herstellers angenommen, ohne sichtbare Schäden. |

## Gegenüberstellung zu den JD79660-Sequenzen (Punkt 5)

Die Fast-Init aus ESPHome ist für den JD79660 und wurde am verbauten Panel nicht gesendet. Die Unterschiede zur F61H-Folge stehen in `display-ssd2681.md`, Abschnitt „Abgleich mit den JD79660-Sequenzen“ (`jd79660.py` MIT; der C++-Teil unter GPLv3 ist nur gelesen). Kern: E6 5D nach PON gegenüber E6 5C vor PON, A5 mit Datenbyte 00 gegenüber A5 ohne Daten, EF und F6 nur beim F61H.

## Offen

- Variante 4, Teilfenster 0x83 PTLW: erst klären, ob PTLW 5 oder 9 Byte erwartet. Der Treiber erlaubt den Befehl bisher nicht (Whitelist `ALLOWED`).
- Reset-Pulsbreiten 2 und 20 ms nicht geprüft; 50 ms funktionieren.
- GPIO13 als Leseleitung (für 0x70 REV und die MTP-Sicherung) nicht geprüft.
- Geisterbilder nach mehr als 3 schnellen Läufen in Folge nicht geprüft.

## Prüfprotokoll mit Log-Auszug vom Board

Firmware v0.1.0, ESP-IDF v5.5.5, Chip ESP32-S3 (v0.2), COM3. Jede Messung wurde einzeln mit BOOT gestartet. Auszug:

```
[221738 ms] MESSUNG variante=1 lauf=1 modus=voll bild=farben temp_c=27.63 drf_ms=20546 busy_fiel=true busy_ohne_strom=true busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=7
[438026 ms] MESSUNG variante=1 lauf=2 modus=voll bild=farben temp_c=28.15 drf_ms=20548 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=8
[659187 ms] MESSUNG variante=1 lauf=3 modus=voll bild=farben temp_c=28.59 drf_ms=20541 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=9
[878327 ms] MESSUNG variante=2 lauf=1 modus=voll bild=halb temp_c=29.57 drf_ms=20541 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=10
[1109385 ms] MESSUNG variante=2 lauf=2 modus=voll bild=halb-invers temp_c=30.24 drf_ms=20539 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=11
[1327843 ms] MESSUNG variante=2 lauf=3 modus=voll bild=schach temp_c=30.01 drf_ms=20538 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=12
[1576213 ms] MESSUNG variante=3 lauf=1 modus=schnell bild=halb temp_c=29.03 drf_ms=12308 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=13
[1838228 ms] MESSUNG variante=3 lauf=2 modus=schnell bild=halb-invers temp_c=27.94 drf_ms=12313 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=14
[2141086 ms] MESSUNG variante=3 lauf=3 modus=schnell bild=schach temp_c=27.30 drf_ms=12315 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=15
[2349634 ms] MESSUNG variante=3-voll lauf=1 modus=voll bild=weiss temp_c=27.10 drf_ms=20550 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=16
```
