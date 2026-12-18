# F3: Aufnahme auf die microSD, Prüfprotokoll

Stand 18.12.2026, Board Waveshare ESP32-S3-ePaper-1.54G, microSD eingelegt. **Teilweise geprüft**, siehe „Offen“.

## Umfang

- `aufnahme.rs`: Aufnahme-Thread (32 KB Stapel) schreibt 16 kHz, 16 Bit, mono als WAV nach `/sdcard/cerebro/aufnahmen/JJJJ-MM-TT/<id>.wav`, dazu `<id>.json` (Spezifikation 6). Der WAV-Kopf wird alle 5 s und am Ende mit der aktuellen Länge überschrieben, am Ende `sync_all`.
- Marker (HOCH kurz), Pause (RUNTER kurz, am unmodifizierten Board auch PWR), Stopp (REC kurz bzw. BOOT). Pausierter Ton wird gelesen und verworfen, die Zeiten zählen auf der Wanduhr (`cerebro_core::recording::Session`).
- Ablauf: REC, Startmuster (80 ms Motor, 150 ms Abstand), dann erst Aufnahmebeginn, LED an, Motor gesperrt. Fehler (keine Karte, Karte voll, Schreibfehler) gehen als `Event::Failed` an die Oberfläche, dazu das Fehlermuster.
- Tonquelle hinter `AudioSource`. Bis der ES8311 angebunden ist, liefert `RampSource` einen Zähler im Echtzeittakt; `pruefe` (Konsole) liest die letzte Datei zurück und zählt Sprünge im Zähler. Jede verlorene oder doppelte Probe wäre ein Sprung.
- `bus.rs`: gemeinsamer I²C-Bus für Uhr, SHTC3 und später den Codec.
- `sdkconfig.defaults`: lange Dateinamen (`CONFIG_FATFS_LFN_HEAP`), ohne sie scheiterte das Anlegen mit „Invalid argument (os error 22)“.

## Ergebnisse am Board

Aufnahme 31,7 s mit Marker und 8 s Pause (Konsole):

```
Aufnahme gestartet (Plugin 0, Prüfquelle)
Geste Up Short ... Aktion Some(SetMarker)
Geste Down Short ... paused: true ... TogglePause
Geste Down Short ... paused: false ... TogglePause
Aufnahme gespeichert: 20261218-085852-f54e /sdcard/cerebro/aufnahmen/2026-12-18/20261218-085852-f54e.wav (31745 ms, 759926 Byte Ton, längster Schreibvorgang 31 ms)
Aufnahme prüfen: ... Datei 759970 Byte, Kopf ok (Länge 759926), 379963 Proben = 23747 ms, Sprünge im Zähler: 1
```

Befund: 31 745 ms gesamt minus rund 8 000 ms Pause ergibt 23 747 ms Ton; genau ein Sprung (die Pause), sonst lückenlos. Kopf und Dateilänge passen zusammen.

Aufnahme 113 s ohne Pause (Thread mit 32 KB Stapel): `112934 ms, 3615382 Byte Ton, längster Schreibvorgang 42 ms`. 3 615 382 Byte sind 112,98 s Ton. Rückprüfung mit `pruefe` für diese Datei nicht gelaufen.

## Gefundener Fehler

Mit 16 KB Stapel stürzte das Board 17 bis 40 s nach Aufnahmebeginn ab („Guru Meditation Error: Cache error, MMU entry fault“, Rücksprungadresse im Backtrace zeigte in den Datenspeicher, also zerstörter Stapel). Mit 32 KB lief die Aufnahme 92 s und 113 s ohne Absturz.

## Offen

- Fertig-Kriterium „10 Minuten ohne Aussetzer“: Der Lauf brach ab, weil das Board während des Tests nicht mehr am PC hing (kein COM-Port, keine Ausgabe). Muss wiederholt werden.
- Metadaten-JSON: geschrieben, Inhalt am Board noch nicht zurückgelesen (`pruefe` zeigt ihn seit dem letzten Stand mit an).
- Echter Ton: braucht den ES8311-Treiber; bis dahin nur die Prüfquelle.
- LED und Motor sind am Board nicht bestückt (siehe F2).
