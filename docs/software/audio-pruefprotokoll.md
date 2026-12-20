# Prüfprotokoll Audio (ES8311)

Stand 18.12.2026, Board ESP32-S3-ePaper-1.54G (G-Panel), USB-Betrieb, Firmware Branch `fw/audio`.

## Umsetzung

- `software/firmware/src/audio.rs`: I²S0 Vollduplex (16 kHz, 16 Bit, mono links, MCLK 256 × fs = 4,096 MHz), ES8311 als Slave. Registerfolge nach Espressif-Treiber aus dem Waveshare-Beispiel (Apache-2.0, `NOTICE.md`).
- GPIO42 versorgt den Audioteil (LOW = an), GPIO46 schaltet den Verstärker (HIGH = an, nur während der Wiedergabe). Bisher stand GPIO42 als „PA_EN“ in der Pinbelegung; mit GPIO42 HIGH antwortet der Codec zwar auf I²C, das Mikrofon liefert aber nur Nullen.
- Sende- und Empfangskanal laufen dauerhaft: Im Vollduplex erzeugt der Sendekanal die Takte, ohne ihn kommen keine Daten.
- Töne (Start, Fehler) über den Lautsprecher, Aufnahme vom Mikrofon, Wiedergabe von WAV-Dateien (Konsole `spiele <pfad>`), `test ton start|fehler`, `test quelle zaehler|mikro`.
- Aufnahme: eigener Lese-Thread mit 4 s Puffer im PSRAM (8 Blöcke × 16 KB) vor dem Schreib-Thread. Grund: Schreibvorgänge auf die Karte dauern bis 468 ms, der DMA-Puffer fasst 511 ms; ohne Entkopplung fehlten 2 058 ms in 10 min.
- Aufnahme-Thread 16 KB statt 32 KB Stapel (gemessen rund 4 KB belegt), sonst reicht der interne RAM neben den DMA-Puffern nicht.

## Ergebnisse am Board

| Prüfung | Ergebnis |
|---|---|
| Kennung ES8311 (Reg. 0xFD/0xFE) | `83 11` |
| Mikrofon, 21 s Raum leise | Spitze 27 827, Mittel 115 |
| Mikrofon, 9,7 s | Spitze 22 706, Mittel 686 |
| Prüfquelle mit Lese-Thread, 11,9 s | 0 Sprünge, Ende vollständig |
| Wiedergabe WAV von Karte | ohne Fehler; fehlende Datei wird gemeldet |
| 10 min Mikrofon ohne Lese-Thread | 609 802 ms Laufzeit, 607 744 ms Ton: 2 058 ms verloren, längster Schreibvorgang 468 ms |
| 10 min Mikrofon mit Lese-Thread, `opt-level = "s"` | Neustart nach 330 s (Interrupt-Watchdog), siehe unten |
| 20 min Prüfquelle, `opt-level = 2` (E6) | 1 199 724 ms, 38,4 MB Ton, kein Reset; längster Schreibvorgang 2 873 ms (vom 4-s-Puffer aufgefangen) |
| 20 min Mikrofon und Audio, `opt-level = 2` (E7) | kein Reset, Aufnahme endete nach 1 206 s mit „No space left on device“ (Karte, siehe unten) |
| 30 min Leerlauf, `opt-level = 2` (E8) | kein Reset, Board gesamt 51 min ohne Reset |
| 20 min Mikrofon, neu formatierte Karte (FAT32, 30 GB), Puffer 4 s (E9) | 1 199 991 ms, 38,39 MB Ton, kein Reset; längster Schreibvorgang 3 634 ms (knapp unter dem 4-s-Puffer) |
| 20 min Mikrofon, Endkonfiguration mit Puffer 8 s und Warnung „Puffer voll“ (E10) | 1 200 194 ms, 38,41 MB Ton, kein Reset, keine Warnung „Puffer voll“; längster Schreibvorgang 3 521 ms |

Hörprobe: Ton und Wiedergabe hat noch niemand angehört; das Log zeigt nur, dass ohne Fehler ausgegeben wurde.

## Absturz bei langen Aufnahmen (Stand 18.12.2026)

Mit `opt-level = "s"` startete das Board in jedem Lauf mit Schreiben auf die Karte nach 5 bis 550 s neu (`rst:0x8 TG1WDT_SYS_RST`, stumm) oder lief in `StoreProhibited` im ROM-`memcpy`, immer aus `Vec<Event>::extend` in der Hauptschleife (`ui_events.extend(...)`), mit Müll als Ziel und Länge. Einmal ein Neustart im Leerlauf nach 10 min.

Eingegrenzt und ausgeschlossen (je 15 bis 20 min Läufe):
- Audio und I²S (Absturz auch mit abgeschaltetem Audio, `fw-ohne_audio`)
- Heap-Beschädigung: `heap_caps_check_integrity_all` jede Sekunde blieb bis zum Absturz sauber
- Pufferherkunft: Absturz auch mit 4-KB-Stücken aus dem internen RAM
- Überlappende Stapel (Coredump: Stapelgrenzen aller Tasks)
- Kernwechsel: Absturz auch mit allen Threads an Kern 0
- I²C: Absturz auch ohne jeden I²C-Zugriff
- Behobene, aber nicht ursächliche Fehler: I²S-DMA-Puffer 511 statt 512 Frames, Aufnahmeblöcke genau 16 384 Byte (internes RAM statt PSRAM)

Behebung: `opt-level = 2` statt `"s"` in `Cargo.toml`. Danach zwei Aufnahmen zu je 20 min und 30 min Leerlauf ohne Reset. Die Ursache liegt vermutlich im Xtensa-Compiler (esp-Fork von Rust 1.100 nightly, 16.11.2026); belegt ist das nicht, der Zusammenhang ist statistisch (acht Abstürze mit `"s"`, keiner mit 2). Die endgültige Konfiguration ohne Diagnose und ohne Heap-Poisoning lief danach zweimal je 20 min sauber (E9, E10).

## SD-Karte

Die Karte (60 GB) hat eine erste Partition von nur 252 MB; die Firmware mountet die erste Partition (`karte` in der Konsole: „Volume 252 MB“). Die Tests hatten sie gefüllt („No space left on device“). Die Firmware hat den Fehler sauber behandelt: Aufnahme beendet, Fehlermeldung, kein Absturz. Seit dem 19.12.2026 hat die Karte eine einzige FAT32-Partition mit 30 GB (diskpart; `karte` zeigt „Volume 30704 MB“); die alte Partition war ein Raspberry-Pi-Bootimage. FAT32 darf unter Windows höchstens 32 GB haben, exFAT bindet das ESP-IDF hier nicht ein.

## Puffer bei Schreibspitzen

Schreibvorgänge auf die Karte dauerten bis 3,6 s. Läuft der Zwischenpuffer voll, blockiert der Lese-Thread, und der I²S-Puffer (0,5 s) läuft unbemerkt über. Deshalb gilt seit 19.12.2026: 16 Blöcke (8 s, 128 KB PSRAM) und eine Warnung „Puffer voll, Ton kann verloren gehen“ im Log.

Log-Auszug:

```
I (970833) cerebro_fw::aufnahme: Aufnahme: 330417 ms, Stapelreserve 12448 B
I (974035) cerebro_fw: Laufzeit 973 s, Reset USB | ... Heap intern frei 45 KB, kleinster 14 KB
ESP-ROM:esp32s3-20210327
rst:0x8 (TG1WDT_SYS_RST),boot:0x8 (SPI_FAST_FLASH_BOOT)
I (3823) cerebro_fw: Reset-Grund 5 (Interrupt-Watchdog)
I (3824) cerebro_fw: Vorheriger Lauf: begann mit Reset USB, lief mindestens 973 s
```

```
I (3928) cerebro_fw::audio: ES8311: Kennung 83 11
I (3959) cerebro_fw::audio: ES8311: eingerichtet (16 kHz, 16 Bit, MCLK 4,096 MHz)
I (190517) cerebro_fw::aufnahme: Aufnahme gespeichert: 20261218-115936-ad8b ... (20996 ms, 671744 Byte Ton, längster Schreibvorgang 18 ms)
I (194254) cerebro_fw: Aufnahme prüfen: ... 335872 Proben = 20992 ms, ..., Pegel Spitze 27827, Mittel 115
I (19867) cerebro_fw::aufnahme: Aufnahme gespeichert: 20261218-122232-20e6 ... (11874 ms, 381076 Byte Ton, längster Schreibvorgang 60 ms)
I (24128) cerebro_fw: Aufnahme prüfen: ... 190538 Proben = 11908 ms, Sprünge im Zähler: 0
```
