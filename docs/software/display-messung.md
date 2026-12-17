# Display-Messung (Auftrag Display, Teil 1)

Stand 17.12.2026. Panel GDEM0154F61H mit SSD2681 am Waveshare ESP32-S3-ePaper-1.54G, Treiber `software/cerebro-epd`, Messreihe in `software/firmware/src/display_messung.rs` (Feature `display-messung`). Gemessen ist die Zeit von gesendetem DRF (0x12) bis BUSY HIGH. Die Temperatur kommt vom SHTC3 unmittelbar vor dem Refresh. Zwischen zwei Refreshs lagen mindestens 180 s, Temperaturgrenze 15 bis 35 °C.

Stand dieses Berichts: Varianten 1 bis 4 und die Boardprüfungen sind erledigt. Variante 4 (Teilfenster PTLW) wurde mit dem Feature `display-messung-teilfenster` gemessen.

## Ergebnis

| Variante | Modus | Dauer (DRF bis BUSY HIGH) | Temperatur | Sichtprüfung (Traum) |
|---|---|---|---|---|
| 1 Vier Farben | Voll | 20,55 / 20,55 / 20,54 s | 27,6 / 28,2 / 28,6 °C | Farben richtig, keine Geisterbilder |
| 2 Schwarz/Weiß | Voll | 20,54 / 20,54 / 20,54 s | 29,6 / 30,2 / 30,0 °C | sauber; bei Lauf 1 Geisterbilder nicht ausdrücklich genannt |
| 3 Schnell | Schnell | 12,31 / 12,31 / 12,32 s | 29,0 / 27,9 / 27,3 °C | sauber, keine Geisterbilder |
| Kontrolle nach 3 | Voll, ganz weiß | 20,55 s | 27,1 °C | komplett weiß, nichts steht mehr |

- Schwarz/Weiß ist im Voll-Refresh nicht schneller als vier Farben.
- Der schnelle Modus spart rund 8,2 s je Bildwechsel (12,3 s statt 20,5 s) und blieb nach drei Läufen ohne sichtbare Geisterbilder. Die Regel „nach höchstens 5 schnellen Refreshs ein Voll-Refresh“ gilt weiter; mehr als 3 schnelle in Folge wurden nicht geprüft.
- Standard für die Oberfläche: der schnelle Modus, siehe „Entscheidung“. In der Oberfläche (F4) liefen 5 schnelle Refreshs in Folge ohne Geisterbild, danach ein Voll-Refresh (`f4-pruefprotokoll.md`).
- Ausreißer: keine. Alle 16 Refreshs endeten mit BUSY HIGH, kein Timeout.

Frühere Reihe (selbstlaufend, 6 Messungen, ohne Einzelbeschreibung, dann gestoppt): Varianten 1 und 2 mit 20,55 / 20,55 / 20,55 s und 20,55 / 20,55 / 20,55 s bei 26,8 bis 27,6 °C, übereinstimmend mit den Werten oben. Traum sah danach das Schachbrett ohne Auffälligkeit.

## Variante 4: Teilfenster 0x83 PTLW

Fenster 200 × 24 px, Spalten 0 bis 199, Zeilen 88 bis 111, PMODE=1. Ablauf: Voll-Init wie Variante 1 (E9 01), PON, PTLW, DTM, DRF, POF, DSLP. Dass PTLW nach PON kommt, war eine Annahme; es hat funktioniert. Vorher stand das Panel ganz weiß, die Bilddaten waren ganz Schwarz. Nach jedem Versuch folgte ein Voll-Refresh auf Weiß, ebenfalls mit gesendetem PTLW (PMODE=0, ganzes Panel).

| Test | PTLW | DTM | Dauer | Temperatur | Sichtprüfung (Traum) |
|---|---|---|---|---|---|
| 4a | 9 Byte | ganzes Bild (10 000 Byte) | 20,55 s | 27,0 °C | schwarzer Streifen in der Mitte, Rest weiß, scharfe Kanten, volle Breite, kein Ghosting |
| 4b | 9 Byte | nur Fenster (1200 Byte) | 20,55 s | 27,5 °C | Streifen in der Mitte, Rest weiß, sauber |
| 4c | 5 Byte | ganzes Bild | 20,55 s | 27,8 °C | ganzes Display schwarz, Fenster ignoriert |
| 4d | 5 Byte | nur Fenster | nicht gemessen | | auf Wunsch von Traum entfallen (nach 4c ohne neue Aussage) |
| Zurück (3 ×) | 9 oder 5 Byte, PMODE=0 | ganz weiß | 20,55 / 20,55 / 20,55 s | 28,0 / 27,5 / 27,9 °C | alles weiß, kein Rest des Streifens |

Ergebnis:

- **PTLW erwartet 9 Byte**: je ein Nullbyte vor jeder Adresse, danach PMODE (Datenblatt S. 12 und 23). Mit 5 Byte wird das Fenster nicht erkannt. Die Parameterliste A bis E im Datenblatt stimmt so nicht.
- **DTM liefert bei PMODE=1 beide Formen**: Das ganze Bild (4a) und nur die Fensterdaten (4b) ergeben dasselbe Bild.
- **Kein Zeitgewinn.** Das Teilfenster braucht 20,55 s wie ein Voll-Refresh, die Fläche ist kleiner, der Refresh nicht schneller. Es ersetzt den schnellen Modus (12,3 s) nicht.
- Je Versuch ein Teil-Refresh, danach Voll-Refresh auf Weiß; es blieben keine Spuren. Mehrere Teil-Refreshs in Folge (bis 5 nach Hersteller-Hinweis) wurden nicht gemessen.
- Teilfenster und schneller Modus wurden nicht kombiniert.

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

## Reset, Lesbarkeit von GPIO13, MTP (Feature `display-ident`)

| Punkt | Ergebnis |
|---|---|
| GPIO13 lesbar | ja: REV (0x70) liefert `48 01 01`, abgetastet auf HIGH, ohne Dummy-Bit (Halbduplex, von Hand getaktet) |
| Reset 50 ms / 20 ms / 2 ms | alle drei: BUSY HIGH und REV `48 01 01` danach. Das Board schaltet bei keiner Breite ab. Standard bleibt 50 ms (Hersteller) |
| MTP_STAT / PGM_STAT | `01 06 2d` / `00` |
| MTP-Sicherung | 4096 Byte, zweimal identisch gelesen, `waveform/werk-mtp.bin` |

## Offen

- Mehr als 5 schnelle Refreshs in Folge sind laut Hersteller-Hinweis nicht vorgesehen und wurden nicht gemessen.
- Mehrere Teil-Refreshs in Folge und Teilfenster im schnellen Modus: bewusst nicht gemessen, weil das Teilfenster keine Zeit spart (Variante 4).

## Entscheidung

Traum, 17.12.2026: Der schnelle Modus (12,3 s) ist Standard für die Oberfläche, mit einem Voll-Refresh nach höchstens 5 schnellen Refreshs (Auftrag Display, Teil 1, Variante 3). Das neue Crate `cerebro-epd` ist freigegeben.

## Prüfprotokoll mit Log-Auszug vom Board

Firmware v0.1.0, ESP-IDF v5.5.5, Chip ESP32-S3 (v0.2), COM3. Jede Messung wurde einzeln mit BOOT gestartet. Auszug Varianten 1 bis 3:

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

Auszug Variante 4 (`--features display-messung-teilfenster`):

```
[107263 ms] MESSUNG variante=4a-neun-voll lauf=1 modus=teil bild=schwarz temp_c=27.02 drf_ms=20552 busy_fiel=true busy_ohne_strom=true busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=17
[332210 ms] MESSUNG variante=4-zurueck lauf=1 modus=voll-ptlw bild=weiss temp_c=27.98 drf_ms=20549 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=18
[570312 ms] MESSUNG variante=4b-neun-fenster lauf=1 modus=teil bild=schwarz temp_c=27.52 drf_ms=20550 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=19
[858682 ms] MESSUNG variante=4-zurueck lauf=1 modus=voll-ptlw bild=weiss temp_c=27.47 drf_ms=20552 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=20
[1209009 ms] MESSUNG variante=4c-fuenf-voll lauf=1 modus=teil bild=schwarz temp_c=27.84 drf_ms=20548 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=21
[1428592 ms] MESSUNG variante=4-zurueck lauf=1 modus=voll-ptlw bild=weiss temp_c=27.94 drf_ms=20545 busy_fiel=true busy_ohne_strom=false busy_nach_reset=true reset_bis_busy_ms=0 refreshs_nvs=22
```

Auszug Lesewerkzeug (`--features display-ident`, ohne die 128 MTP-Zeilen):

```
[3688 ms] REV (0x70) mit ReadMode { sample_on_low: false, dummy_bits: 0 }: 480101
[3690 ms] REV (0x70) mit ReadMode { sample_on_low: true, dummy_bits: 0 }: 480101
[3691 ms] REV (0x70) mit ReadMode { sample_on_low: false, dummy_bits: 1 }: 900202
[3692 ms] REV (0x70) mit ReadMode { sample_on_low: true, dummy_bits: 1 }: 900202
[3692 ms] GPIO13 ist lesbar, Leseart ReadMode { sample_on_low: false, dummy_bits: 0 }
[3818 ms] RESET_PULS ms=50 busy_high=true rev=480101 ok=true
[3914 ms] RESET_PULS ms=20 busy_high=true rev=480101 ok=true
[3991 ms] RESET_PULS ms=2 busy_high=true rev=480101 ok=true
[4116 ms] PGM_STAT (0xA3) 00 | MTP_STAT (0xA4) 01062d
[5296 ms] MTP gelesen: 4096 Byte, beide Lesungen gleich: true
[5297 ms] MTP: 4059 Byte ungleich 0x00, 2805 Byte ungleich 0xFF
```
