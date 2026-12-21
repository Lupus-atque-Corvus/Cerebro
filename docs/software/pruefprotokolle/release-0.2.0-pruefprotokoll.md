# Prüfprotokoll Release v0.2.0 (20.12.2026)

Gebaut lokal mit `cargo build --release` in `software/firmware` (ESP-IDF v5.5.5, Rust-Toolchain „esp“), Dateien mit `release-dateien.sh` erzeugt. Alle drei Dateien wurden auf das Board geschrieben, so wie es der Web-Flasher später tut (nicht über den Browser, sondern mit `espflash write-bin`):

| Datei | Offset | Größe |
|---|---|---|
| `bootloader.bin` | 0x0 | 22 288 Byte |
| `partitions.bin` | 0x8000 | 3 072 Byte |
| `app.bin` | 0x20000 | 1 849 152 Byte (47 % von ota_0) |

Ergebnis: Das Board startet, Log `Cerebro Firmware 0.2.0 (F0)`, `ESP-IDF v5.5.5`, NVS (WLAN, Schlüssel, Zähler) blieb erhalten. Weitere Prüfungen stehen in `audio-pruefprotokoll.md`, `einrichtung-pruefprotokoll.md` und `ki-pruefprotokoll.md`.

Tests vor dem Bau: Workspace `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` grün (Core 124, epd 22, Host 30 mit 1 ignoriert, Vorschau 2); Firmware `cargo fmt --check`, `cargo clippy --release -D warnings`, `cargo build --release`.

Nicht geprüft: Flashen über den Browser (Web-Flasher), echte OpenAI-Antworten, Hörprobe, Anzeige des Einrichtungs-Bildschirms am Panel, Handy-Test der Einrichtungsseite.
