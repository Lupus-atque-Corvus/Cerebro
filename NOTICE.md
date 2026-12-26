# Lizenz

Cerebro © 2026 Lupus-atque-Corvus

Das gesamte Projekt steht unter der **Creative Commons Namensnennung – Nicht kommerziell 4.0 International (CC BY-NC 4.0)**. Vollständiger Text: [LICENSE](LICENSE).

## Kurz gesagt

| Erlaubt | Bedingung | Nicht erlaubt |
|---|---|---|
| Cerebro nachbauen und für dich nutzen | Urheber nennen | Cerebro als eigenes Werk ausgeben |
| Gehäuse, Code und Anleitung verändern | Lizenz angeben und verlinken | Cerebro, Nachbauten oder veränderte Fassungen verkaufen oder anderweitig kommerziell nutzen |
| Original und Änderungen weitergeben | Änderungen kennzeichnen | |

Für eine kommerzielle Nutzung ist eine gesonderte Erlaubnis des Urhebers nötig.

## Geltungsbereich

Die Lizenz gilt für Hardware (Gehäuse als STL und STEP, Zeichnungen, Verdrahtung, Stückliste), Dokumentation (README, Bauanleitung, Bilder, Planungsdokumente) und Quellcode (CadQuery-Skripte, Firmware, Host-Software, App).

## So nennst du den Urheber

> Cerebro von Lupus-atque-Corvus, https://github.com/Lupus-atque-Corvus/Cerebro, lizenziert unter CC BY-NC 4.0 (https://creativecommons.org/licenses/by-nc/4.0/). Geändert: (deine Änderungen)

## Fremde Bestandteile

Diese Teile gehören ihren Urhebern und stehen unter deren eigenen Lizenzen, nicht unter CC BY-NC 4.0:

- three.js (MIT), eingebettet in die Bauanleitung und den 3D-Viewer (Rev H, `archiv/hardware-rev-h`)
- GSAP (GreenSock Standard License), eingebettet in die Bauanleitung
- Schriften Archivo und IBM Plex Mono (SIL Open Font License 1.1), eingebettet in die Bauanleitung
- Schaltzeichen und Footprints der KiCad-Bibliotheken (CC BY-SA 4.0 mit Ausnahme für Entwürfe, https://www.kicad.org/libraries/license/), eingebettet in die KiCad-Projekte unter `hardware/rev-k/`; die Bauteilkörper der KiCad-3D-Modelle stecken in den STEP-Dateien dort
- Board-Maße, STEP-Daten und Schaltplan-Angaben des Waveshare ESP32-S3-ePaper-1.54G (Apache-2.0, Waveshare)
- Flash- und PSRAM-Einstellungen in `software/firmware/sdkconfig.defaults` und die ADC-Einstellung der Akkumessung, übernommen aus den ESP-IDF-Beispielen 01, 08 und 09 des Repos waveshareteam/ESP32-S3-ePaper-1.54G, Commit a92097f (Apache-2.0, Waveshare)
- Befehlsfolge des E-Paper-Treibers `software/cerebro-epd` (E9 01, PON, DTM, DRF, POF, DSLP und die schnelle Folge EF/F6/E0/E6/A5): eigene Umsetzung nach SSD2681-Datenblatt und Spezifikation GDEM0154F61H (Good Display); die Bytefolge ist belegt durch Waveshare `epd1in54g_V2.py` (MIT, Waveshare). Der Beispielcode von Good Display (ohne Lizenzangabe) diente nur als Referenz, es ist nichts übernommen.
- `docs/software/waveform/werk-mtp.bin`: Auslesung des MTP des eigenen Panels (Werks-Waveform von Good Display), nur zur Sicherung, nicht zur Weitergabe als Bauteil dieses Projekts gedacht; Rechte liegen beim Hersteller.
- Schriften der Geräte-Oberfläche in `software/cerebro-core/fonts/` (BDF-Quellen und daraus erzeugte `.raw`-Atlanten, per `software/tools/schriften/bdf_zu_monofont.py` ohne Änderung der Glyphen umgesetzt):
  - Misc Fixed 6x10 (`fixed-6x10.bdf`) und 7x13 (`fixed-7x13.bdf`), X11 misc-fixed, BDF aus https://github.com/olikraus/u8g2 (`tools/font/bdf/`), Public Domain (Vermerk in den Dateien: „Public domain font. Share and enjoy.“)
  - Spleen 8x16, 12x24 und 16x32 (`spleen-*.bdf`), Version 2.1.0, https://github.com/fcambus/spleen, Copyright (c) 2018-2024 Frederic Cambus, BSD 2-Clause, Lizenztext in `software/cerebro-core/fonts/SPLEEN-LICENSE.txt`
- Gestaltung der Geräte-Oberfläche (Entwurf 1 „Etikett auf Perforation“): Auftragsarbeit für dieses Projekt, Maßblatt und Referenzrenderer vom 20.12.2026
- axum und tokio (MIT) im Host `cerebro-host`, über Cargo eingebunden
- reqwest (MIT oder Apache-2.0) im Host `cerebro-host` für die OpenAI-API, über Cargo eingebunden
- serde_json (MIT oder Apache-2.0) im Host `cerebro-host` und in der Firmware `cerebro-fw`, über Cargo eingebunden
- espressif/mdns (Apache-2.0, Espressif Systems), ESP-IDF-Komponente aus der Komponenten-Registry von Espressif, in der Firmware `cerebro-fw` für `cerebro.local`; Version in `software/firmware/components_esp32s3.lock`
- Registerfolge des ES8311 in `software/firmware/src/audio.rs` (Init, Takt-Teiler für 16 kHz bei MCLK 4,096 MHz, Lautstärke, Mikrofon) nach dem Espressif-Treiber `es8311.c` (Apache-2.0, Copyright 2015-2022 Espressif Systems) aus waveshareteam/ESP32-S3-ePaper-1.54G, Commit a92097f, Example/Arduino_3.2.0/examples/07_Audio_out; Belegung GPIO42 (Audio-Versorgung) und GPIO46 (Verstärker) aus Example/ESP-IDF_5.5.1/07_Audio_Test
- Build-Gerüst der Firmware (`build.rs`, `.cargo/config.toml`, `rust-toolchain.toml`) nach der Vorlage esp-rs/esp-idf-template (Apache-2.0, esp-rs)

Die Namen von Herstellern und Produkten gehören ihren Inhabern.
- ESP Web Tools 10.5.2 (Apache-2.0, ESPHome/Open Home Foundation), unverändert unter `web-flasher/vendor/esp-web-tools/`, Lizenztext liegt dabei; Flash-Oberfläche des Web-Flashers
- Produktdemo `website/demo/`: three.js 0.158.0 (MIT) und GSAP 3.12.5 (GreenSock Standard License), unverändert unter `website/demo/lib/`; Schrift Familjen Grotesk (SIL Open Font License 1.1) und die aus `spleen-16x32.bdf` erzeugte Überschriftenschrift (BSD 2-Clause), beide in `index.html` eingebettet; Lizenztexte in `website/demo/lizenzen/`
- Gradle Wrapper (`archiv/android-webview/gradlew`, `gradle/wrapper/gradle-wrapper.jar`, Apache-2.0), Kopie aus dem Flutter-SDK, nur im Archiv
