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
| 10 min Mikrofon mit Lese-Thread | **abgebrochen nach 330 s durch Interrupt-Watchdog** (siehe unten) |

Hörprobe: Ton und Wiedergabe hat noch niemand angehört; das Log zeigt nur, dass ohne Fehler ausgegeben wurde.

## Offener Fehler: Neustart durch Interrupt-Watchdog

`rst:0x8 (TG1WDT_SYS_RST)` ohne Panik-Ausgabe und ohne neuen Coredump, nach 330 s Aufnahme, Display und WLAN aus. Gleiches Bild wie k21 (Prüfquelle, ohne I²S); dazu einmal beim Start „Double exception“ in `multi_heap_internal_lock` (Anzeige-Thread). Vermutung: Heap-Beschädigung, das Programm dreht dann mit gesperrten Interrupts im Heap-Lock. Nächster Schritt eigener Branch: Heap-Poisoning einschalten und den Lauf wiederholen.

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
