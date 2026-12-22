# Cerebro: Anweisungen für Claude Code

Cerebro ist ein selbstgebautes Erinnerungsgerät auf Basis eines Waveshare ESP32-S3-ePaper-1.54: heute das 1.54G, Ziel das Schwarz/Weiß-Board (SKU 32298, V2, bestellt). Die Firmware entsteht in Rust auf `esp-idf-svc` und spricht selbst mit OpenAI; der PC-Host auf Traums Windows-PC ist optional.

Pflichtlektüre vor jeder Aufgabe:
- `docs/software/spezifikation.md`: Funktionen, Bedienung, Architektur, Meilensteine F0 bis F9 und H1 bis H6
- `docs/roadmap.md`: Reihenfolge und Stand aller Arbeiten (Phasen H, S, G, W), nach jeder erledigten Aufgabe nachführen
- `hardware/basis-board/README.md`: Basis-Board, Schaltplan-Befunde, J1
- Hardware Rev H (Gehäuse, Freiverdrahtung) ist seit 21.12.2026 archiviert (`archiv/`), nicht mehr gültig. Pinbelegung unten gilt weiter.

## Arbeitsregeln

- Sprache mit Traum: Deutsch. Antworten knapp und direkt, ohne Emojis, ohne Rückfragen am Ende, wenn keine Entscheidung nötig ist.
- Code-Kommentare und Commit-Nachrichten auf Deutsch, Bezeichner auf Englisch.
- Ein Branch und ein Pull Request pro Meilenstein oder Aufgabe. Branch-Namen: `fw/f0-bringup`, `core/gesten`, `host/h1-empfang`, `docs/...`.
- Pull Requests selbst mergen, sobald Build und Tests grün sind, für Hardware-Teile das Prüfprotokoll mit Log-Auszug vom Board vorliegt und das Ergebnis im PR und in der Antwort steht (Freigabe Traum 12.12.2026, gilt als Ausnahme im Sinne der Organisationsregeln). Kein Merge bei roten Prüfungen, offenen Review-Befunden oder offenen Rückfragen. Die Rückfragepflichten unten (Abhängigkeiten, CI, Infrastruktur, kostenpflichtige Dienste) und die Freigabe vor LUT-Versuchen gelten weiter.
- Vor „fertig“: Build und Tests ausführen und die Ergebnisse im PR und in der Antwort nennen. Für Hardware-Teile zusätzlich das Prüfprotokoll mit Log-Auszug vom Board.
- Rückfrage vor neuen Abhängigkeiten (Crates, ESP-IDF-Komponenten), vor Änderungen an CI und an Infrastruktur.
- Keine Secrets im Repository oder im Chat: WLAN-Passwörter und das Host-Token liegen in NVS auf dem Gerät, API-Schlüssel nur als Umgebungsvariable auf dem PC. `.env` und ähnliche Dateien stehen in `.gitignore`.
- Keine kostenpflichtigen Dienste, Abos oder API-Schlüssel ohne ausdrückliches OK von Traum. Das gilt auch für die Claude-API.
- Lizenz CC BY-NC 4.0, siehe `NOTICE.md`. Fremden Code nur übernehmen, wenn die Lizenz passt; Herkunft im Kommentar und in `NOTICE.md` nennen.
- Steht etwas in der Spezifikation als „Vorschlag“ und passt es am Board nicht, Abweichung im PR begründen und die Spezifikation im selben PR anpassen.

## Einrichtung auf Windows (einmalig)

1. Voraussetzungen prüfen: `git --version`, `python --version` (Python 3 braucht der ESP-IDF-Build), Rust über rustup mit MSVC-Toolchain. Fehlen die Visual Studio Build Tools mit „Desktopentwicklung mit C++“, Traum um die Installation bitten.
2. Repository in einen kurzen Pfad klonen, zum Beispiel `C:\dev\cerebro`. Der ESP-IDF-Build erzeugt sehr tiefe Pfade; Windows bricht bei langen Pfaden ab. Zusätzlich `git config --global core.longpaths true`. Selbst `C:\dev\cerebro` ist für `esp-idf-sys` zu lang (Ausgabeverzeichnis höchstens 88 Zeichen). Die Firmware baut deshalb nach `C:\cerebro-out` (`target-dir` in `software/firmware/.cargo/config.toml`), ESP-IDF und Werkzeuge liegen unter `%USERPROFILE%\.espressif`.
3. `cargo install espup --locked`, dann `espup install`. Danach ein neues Terminal öffnen.
4. `cargo install ldproxy espflash cargo-generate --locked`.
5. Board per USB-C anschließen, `espflash board-info` muss den Chip ESP32-S3 und den COM-Port zeigen.
6. Verbindet espflash nicht: BOOT gedrückt halten, USB einstecken, BOOT loslassen, erneut versuchen.
7. Vor dem ersten Build prüfen, welche ESP-IDF-Version `esp-idf-sys` baut. Die Waveshare-Beispiele verlangen ESP-IDF 5.5.1 oder neuer. Version in `software/firmware/.cargo/config.toml` über `ESP_IDF_VERSION` festlegen und im PR nennen. Festgelegt: v5.5.5 (Standard von `esp-idf-sys` 0.39). Der erste Build lädt und kompiliert ESP-IDF und dauert rund 30 Minuten.

## Bauen und Prüfen

Host-Crates und Core (`software/`):

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Firmware (`software/firmware/`):

```
cargo fmt --check
cargo clippy --release -- -D warnings
cargo build --release
cargo run --release        # flasht und öffnet den Monitor (Runner: espflash flash --monitor)
```

Die Firmware ist nicht Teil des Workspace in `software/`; die Workspace-Befehle prüfen sie nicht mit.

## Hardware-Regeln, die die Firmware einhalten muss

- **GPIO17 sofort nach dem Start auf HIGH** und im Deep-Sleep halten. Sonst schaltet das Board im Akkubetrieb ab.
- **Konsole nur über USB-Serial-JTAG** (`CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG=y`). GPIO43 und GPIO44 sind UART0 und sind mit VBUS-Erkennung und LED belegt.
- **Flash und PSRAM** (ESP32-S3-PICO-1-N8R8, PSRAM an GPIO33 bis 37): Einstellungen aus der `sdkconfig.defaults` der Waveshare-ESP-IDF-Beispiele übernehmen, nicht raten.
- **E-Paper**: Refresh erst nach BUSY frei, nach jedem Refresh Panel in den Sleep-Modus, Betrieb nur zwischen 0 und 40 °C. Im Ruhezustand höchstens ein Refresh je 180 s, mindestens einer in 24 h. Während aktiver Bedienung (Menü offen, Bildschirmwechsel per Taste, dazu die selbsttätige Rückkehr zum Start danach) dürfen Refreshs direkt aufeinander folgen (Entscheidung Traum 11.12.2026, Einzelheiten Spezifikation 2.3). Jeden Refresh in NVS mitzählen. Oberfläche nur Schwarz und Weiß. Verbaut ist das Panel GDEM0154F61H mit Controller SSD2681 (Aufdruck „F61H“, bestätigt 12.12.2026), nicht der JD79660 aus dem Waveshare-Datenblatt: JD79660-spezifische Befehle und Sequenzen nicht ungeprüft senden, jeden Befehl gegen das SSD2681-Datenblatt prüfen. Nie OTP- oder MTP-Befehle senden (SSD2681: 0x90, 0x91, 0xA2; vollständige Liste in `docs/software/display-ssd2681.md`); vor dem ersten Refresh mit eigener LUT Traums OK abwarten (Auftrag Display).
- **Motor nie während einer Aufnahme.** Vibration koppelt ins Mikrofon ein. Erzwungen in `cerebro_core::haptics`, nicht nur beim Aufrufer.
- **Status-LED leuchtet während jeder Aufnahme**, nicht abschaltbar (§ 201 StGB).
- **Motor nur über den DRV2605L** (I²C 0x5A) auf der Zusatzplatine Rev K. Nie Register 0x1E schreiben: Bit 0 brennt die Einstellungen unumkehrbar in den Chip (OTP). Kalibrieren nur auf Befehl (`haptik kalibrieren`), nicht beim Start.
- **GPIO44 (Status-LED, aktiv LOW)** direkt nach GPIO17 auf HIGH, Pull-up bleibt an; im Deep-Sleep HIGH halten.
- **GPIO43 (VBUS-Erkennung) nie als Ausgang treiben**, kein Pull-up: Der Pin hängt an einem Spannungsteiler.
- **Weckimpuls des Docks:** Erscheint VBUS, geht GPIO2 kurz auf LOW. RUNTER immer über `cerebro_core::dock` auswerten.
- **Pins ohne angeschlossene Teile** (unmodifiziertes Board) trotzdem konfigurieren. Die Firmware muss auf dem Board ohne Zusatzelektronik und nach dem Umbau ohne Codeänderung laufen, siehe Spezifikation Abschnitt 4.
- **GPIO3** ist Strapping-Pin und teilt sich die Leitung mit der grünen Onboard-LED. F0 hat gemessen: beim Firmware-Start (rund 3,6 s nach dem Reset, interner Pull-up aktiv) und im Betrieb HIGH. Den Pegel im Moment des Resets (Strapping) belegt das nicht. Verhalten beim Drücken erst mit eingelötetem REC-Taster prüfbar.

## Pinbelegung

| GPIO | Funktion | Hinweis |
|---|---|---|
| 0 | BOOT | Ersatz-REC auf dem unmodifizierten Board |
| 1 | Taste HOCH | Zusatzplatine, Pull-up, aktiv LOW, weckt aus Deep-Sleep |
| 2 | Taste RUNTER | Zusatzplatine, Pull-up, aktiv LOW, weckt aus Deep-Sleep; dazu Weckimpuls des Docks (0,12 bis 0,20 s LOW, gerechnet) |
| 3 | Taste REC | Zusatzplatine, Pull-up, aktiv LOW, weckt aus Deep-Sleep; Strapping-Pin, grüne Onboard-LED |
| 4 | Akkuspannung | Teiler 200 kΩ / 200 kΩ |
| 5 | RTC-Interrupt | PCF85063 |
| 6 | E-Paper Power-Enable | LOW = Panel an (am Board bestätigt 17.12.2026) |
| 7, 21 | Touch | reserviert, nicht benutzen |
| 8 | E-Paper BUSY | LOW = beschäftigt, HIGH = bereit (am Board bestätigt 17.12.2026) |
| 9 | E-Paper RST | Impuls 50, 20 und 2 ms getestet, alle gehen |
| 10 | E-Paper D/C | |
| 11 | E-Paper CS | |
| 12 | E-Paper SCLK | |
| 13 | E-Paper SDI | lesbar (Halbduplex, REV `48 01 01`, 17.12.2026) |
| 14 | I²S MCLK | |
| 15 | I²S SCLK | |
| 16 | I²S ASDOUT | Mikrofondaten vom Codec |
| 17 | Power-Hold | sofort HIGH |
| 18 | PWR-Taster / Schieber | gedrückt = LOW (gemessen in F0); am unmodifizierten Board im Modus `taster` zugleich RUNTER (F1); Rev K: Schieber an Key2 Pin 2, Modus `schieber` |
| 19, 20 | USB D−/D+ | Flashen, Konsole |
| 33 bis 37 | PSRAM | nicht benutzen |
| 38 | I²S LRCK | |
| 39, 40, 41 | microSD CLK, D0, CMD | SDMMC 1-Bit, kein SPI-Modus |
| 42 | Audio-Versorgung | LOW = an (Waveshare `Audio_PWR_PIN`); erst damit liefert das Mikrofon Signal, am Board bestätigt 18.12.2026. Vor dem ersten I²C-Zugriff und vor dem Einhängen der Karte einschalten: Bis dahin hält der Audioteil SDA und SCL auf LOW, und beim Einschalten fällt eine schon eingehängte Karte aus (am Board gemessen 23.12.2026) |
| 43 | VBUS-Erkennung | nur Eingang, kein Pull-up; HIGH = Strom am Dock oder USB; Teiler 100 kΩ / 180 kΩ |
| 44 | Status-LED | aktiv LOW, 330 Ω nach 3V3, Pull-up |
| 45 | I²S DSDIN | Wiedergabedaten zum Codec |
| 46 | Verstärker | HIGH = an (Waveshare `pa: 46`) |
| 47, 48 | I²C SDA, SCL | ES8311 0x18, PCF85063 0x51, SHTC3 0x70, DRV2605L 0x5A (Zusatzplatine) |

Quelle: Schaltplan des S/W-Boards (`hardware/basis-board/README.md`), Zusatzplatine aus Rev K (`hardware/rev-k/README.md`, Abschnitt 4). Pin 1 von J1 ist am Board noch nicht bestätigt.
