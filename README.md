<h1 align="center">Cerebro</h1>

<p align="center">
  <b>Das Erinnerungsgerät, das du selbst baust.</b><br>
  Ein Tastendruck nimmt auf. Das Gerät schreibt mit und ordnet ein, mit deinem eigenen OpenAI-Schlüssel. Kein Abo bei uns.
</p>

<p align="center">
  <img alt="Firmware v0.2.0" src="https://img.shields.io/badge/Firmware-v0.2.0-ff5a1f?style=flat-square">
  <img alt="Hardware Rev J in Arbeit" src="https://img.shields.io/badge/Hardware-Rev%20J%20in%20Arbeit-2a2c30?style=flat-square">
  <img alt="ESP32-S3" src="https://img.shields.io/badge/MCU-ESP32--S3-2a2c30?style=flat-square">
  <img alt="Firmware Rust" src="https://img.shields.io/badge/Firmware-Rust%20%C2%B7%20esp--idf--svc-2a2c30?style=flat-square">
  <img alt="Lizenz CC BY-NC 4.0" src="https://img.shields.io/badge/Lizenz-CC%20BY--NC%204.0-2a2c30?style=flat-square">
</p>

<p align="center">
  <a href="docs/roadmap.md">Roadmap</a> ·
  <a href="docs/software/spezifikation.md">Spezifikation</a> ·
  <a href="#installieren">Installieren</a> ·
  <a href="#datenschutz">Datenschutz</a> ·
  <a href="https://github.com/Lupus-atque-Corvus/Cerebro/releases">Downloads</a>
</p>

---

## Was Cerebro ist

Cerebro ist ein kleines Gerät zum Umhängen mit E-Paper-Anzeige. Du drückst REC und sprichst: einen Gedanken, eine Aufgabe, einen Termin. Die Aufnahme landet zuerst auf der microSD-Karte im Gerät. Ist ein WLAN erreichbar, schickt Cerebro sie mit deinem eigenen OpenAI-Schlüssel zur Transkription und Einordnung, ohne PC dazwischen. Auf dem E-Paper stehen danach die offenen Aufgaben und der nächste Termin. Eine Web-Ansicht auf dem Gerät zeigt alles im Browser; ein PC als Sicherung ist optional.

## Stand Dezember 2026

| Bereich | Stand |
|---|---|
| Firmware | **v0.2.0** veröffentlicht: Aufnahme auf microSD, Gesten, Menü mit Plugins, Einrichtungsseite (WLAN, OpenAI-Schlüssel), Transkription und Einordnung am Gerät, Startbildschirm mit Aufgaben und Terminen, Web-Ansicht mit PIN, Zeit per SNTP, Herunterfahren und Akkuwächter |
| Basis-Board | läuft auf dem Waveshare ESP32-S3-ePaper-1.54G; Wechsel auf das Schwarz/Weiß-Board 1.54 (V2) ist beschlossen, Board bestellt |
| Hardware | **Rev J in Arbeit:** Gerät im Querformat, eine Zusatzplatine mit Tasten, Vibration, LED, Ein/Aus-Schieber und Ladekontakten statt Freiverdrahtung, größerer Akku. Rev H (Hochformat, freiverdrahtet) wurde nie gebaut und liegt im [Archiv](archiv/README.md) |
| Apps | Android- und iOS-App (Flutter) mit Synchronisation geplant |
| PC-Host | optional, nimmt Aufnahmen an (Rust, axum) |

Was als Nächstes kommt, in welcher Reihenfolge und warum: **[Roadmap](docs/roadmap.md)**.

## So arbeitet Cerebro

```
 Cerebro (ESP32-S3)                         OpenAI (dein Schlüssel)        Begleiter
 ──────────────────                         ───────────────────────        ─────────
 REC, HOCH, RUNTER, Vibration, LED
 Aufnahme 16 kHz mono auf microSD  ──WLAN──▶  Transkription (gpt-transcribe)
 Einordnung als Aufgabe, Termin   ◀────────   Einordnung (gpt-6-luna)
 E-Paper: Aufgaben, Termin, Briefing
 Web-Ansicht cerebro.local (PIN)   ─────────────────────────────────────▶  Browser, App
 optional: Kopie an den PC-Host    ─────────────────────────────────────▶  PC (Sicherung)
```

Kein Funk während der Aufnahme: Beginnt eine, geht das WLAN sofort aus. Die Status-LED leuchtet während jeder Aufnahme und lässt sich nicht abschalten.

## Technische Daten (Basis-Board)

| Bereich | Daten |
|---|---|
| Basis | Waveshare ESP32-S3-ePaper-1.54 (S/W, V2) bzw. 1.54G, Variante mit Akkuanschluss |
| Prozessor | ESP32-S3-PICO-1-N8R8, 2 × Xtensa LX7 bis 240 MHz, 8 MB Flash, 8 MB PSRAM |
| Funk | WLAN 2,4 GHz, Bluetooth 5 LE |
| Anzeige | 2,9" E-Paper GDEY029T94, 128 × 296 px hochkant, Schwarz/Weiß (Umbau, am Panel noch nicht geprüft); bis v0.2.0 das 1,54"-Panel des Boards |
| Audio | Codec ES8311, MEMS-Mikrofon, Lautsprecher über NS4150B |
| Speicher | microSD (1-Bit-SDMMC) |
| Sensoren | Echtzeituhr PCF85063, Temperatur und Feuchte SHTC3 |
| Energie | LiPo 3,7 V, Laden über USB-C (ETA6098); in Rev J zusätzlich über Ladekontakte im Dock |

Maße, Akku und Bedienelemente von Rev J stehen im Konzept [`hardware/rev-j/README.md`](hardware/rev-j/README.md): 53,9 × 39,4 × 20,1 mm, Akku 600 mAh, alle Tasten an der Oberkante.

## Installieren

Die Firmware hängt als `bootloader.bin`, `partitions.bin` und `app.bin` am [Release](https://github.com/Lupus-atque-Corvus/Cerebro/releases). Der Web-Flasher unter `web-flasher/` spielt sie im Browser (Chrome, Edge) ein, sobald er auf GitHub Pages veröffentlicht ist. Bis dahin per Kommandozeile, NVS (WLAN, Schlüssel) bleibt dabei erhalten:

```
espflash write-bin --chip esp32s3 0x0 bootloader.bin
espflash write-bin --chip esp32s3 0x8000 partitions.bin
espflash write-bin --chip esp32s3 0x20000 app.bin
```

Danach öffnet das Gerät beim ersten Start ein Einrichtungs-WLAN; Name und Passwort stehen auf dem Display.

## Selbst bauen (Firmware und Host)

Voraussetzungen und Windows-Einrichtung stehen in [`CLAUDE.md`](CLAUDE.md), Abschnitt „Einrichtung auf Windows“.

```
# Host-Crates und Core
cd software
cargo test --workspace

# Firmware (eigenes Cargo-Projekt, Ziel xtensa-esp32s3-espidf)
cd software/firmware
cargo build --release
cargo run --release        # flasht und öffnet den Monitor
```

## Repository

```
Cerebro/
├── docs/
│   ├── roadmap.md                 Roadmap: Hardware, Software, Gehäuse, Website, Apps
│   ├── software/spezifikation.md  Funktionen, Bedienung, Architektur, Entscheidungen
│   ├── software/pruefprotokolle/  Prüfprotokolle der Meilensteine
│   ├── software/ui/               Vorschau aller Bildschirme (aus dem Code erzeugt)
│   └── design/oberflaeche/        Gestaltung der Geräte-Oberfläche (Maßblatt, Soll-Bilder)
├── hardware/
│   └── basis-board/               Waveshare-Board: Schaltplan-Befunde, Datenpaket
├── software/
│   ├── cerebro-core/              Gesten, Zustände, Oberfläche, Manifest; auf dem PC testbar
│   ├── cerebro-epd/               E-Paper-Treiber (GDEY029T94 mit SSD1680, altes Farbpanel SSD2681)
│   ├── cerebro-proto/             gemeinsame Typen Gerät und Host
│   ├── cerebro-host/              optionaler PC-Host
│   ├── firmware/                  Firmware auf esp-idf-svc
│   └── tools/                     UI-Vorschau, Schrift-Werkzeug
├── web-flasher/                   Installationsseite (ESP Web Tools)
└── archiv/                        Überholte Stände (Rev H, alte Planung, WebView-App)
```

## Datenschutz

Cerebro wertet Aufnahmen nicht lokal aus. Sobald du einen OpenAI-Schlüssel auf der Einrichtungsseite des Geräts gespeichert und den Hinweis dort bestätigt hast, gilt:

- **Ton und Text verlassen das Gerät.** Jede Aufnahme geht zur Transkription an OpenAI (`gpt-transcribe`), der Text zur Einordnung in Aufgaben und Termine ebenfalls (`gpt-6-luna`). Wie OpenAI die Daten aufbewahrt und verwendet, regeln dessen Bedingungen für die API; lies sie vor der Nutzung.
- **Der Schlüssel liegt unverschlüsselt im Gerät** (NVS-Speicher). Wer das Gerät hat und den Flash ausliest, kommt an ihn. Lege deshalb im OpenAI-Konto ein Kostenlimit und einen eigenen Schlüssel nur für Cerebro an und widerrufe ihn bei Verlust.
- **Kosten** entstehen bei dir, bei OpenAI. Das Gerät zählt Aufnahmeminuten und schätzt die Kosten des Monats; die Zahl steht auf der Einrichtungsseite und ist nur ein Anhaltswert.
- **Ohne Schlüssel** bleibt alles auf der Karte. Der Schlüssel lässt sich auf der Einrichtungsseite oder über die Konsole (`schluessel -`) löschen.
- **Web-Ansicht:** HTTP mit 6-stelliger PIN vom Display, nur im eigenen WLAN, endet nach 10 min ohne Zugriff.
- **Aufnahmen anderer Personen** ohne deren Wissen sind in Deutschland strafbar (siehe unten). Wer sie danach an OpenAI schickt, gibt sie zusätzlich an Dritte weiter.

Das ist keine Rechtsberatung.

## Sicherheit und Recht

- LiPo-Akkus nie kurzschließen, knicken, durchbohren oder anlöten. Nur Zellen mit Schutzschaltung verwenden. Beim Löten am Board ist der Akku immer abgezogen.
- Eine Halskordel bekommt immer einen Sollbruch-Verbinder.
- Nichtöffentlich gesprochene Worte dürfen in Deutschland nicht unbefugt aufgenommen werden (§ 201 StGB). Cerebro zeigt jede Aufnahme mit der Status-LED an; hol dir die Zustimmung aller Beteiligten. Das ist keine Rechtsberatung.

## Mitmachen

Fragen, Fotos deines Nachbaus und Verbesserungen sind willkommen: als Issue oder Pull Request. Messwerte vom echten Board (J1, Panelmaße, Akku, Laufzeit) helfen besonders.

## Lizenz

Cerebro © 2026 Lupus-atque-Corvus · [CC BY-NC 4.0](LICENSE)

Jeder darf Cerebro nachbauen, verändern und weitergeben, mit Nennung des Urhebers und gekennzeichneten Änderungen. Niemand darf Cerebro als eigenes Werk ausgeben oder Cerebro, Nachbauten oder veränderte Fassungen verkaufen. Die Lizenz gilt für Hardware, Dokumentation und Quellcode.

Details, Vorlage zur Urhebernennung und fremde Bestandteile: [NOTICE.md](NOTICE.md).
