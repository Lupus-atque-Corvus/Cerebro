<p align="center">
  <img src="docs/bilder/hero.png" alt="Cerebro, tragbares Erinnerungsgerät mit E-Paper-Anzeige, orangefarbener REC-Taste und Ein/Aus-Schieber" width="420">
</p>

<h1 align="center">Cerebro</h1>

<p align="center">
  <b>Das Erinnerungsgerät, das du selbst baust.</b><br>
  Ein Tastendruck nimmt auf. Das Gerät schreibt mit und erinnert dich, mit deinem eigenen OpenAI-Schlüssel. Kein Abo bei uns.
</p>

<p align="center">
  <img alt="Hardware Rev H" src="https://img.shields.io/badge/Hardware-Rev%20H-ff5a1f?style=flat-square">
  <img alt="Status Prototyp" src="https://img.shields.io/badge/Status-Passprobe%203D--Druck-2a2c30?style=flat-square">
  <img alt="ESP32-S3" src="https://img.shields.io/badge/MCU-ESP32--S3-2a2c30?style=flat-square">
  <img alt="Firmware Rust" src="https://img.shields.io/badge/Firmware-Rust%20%C2%B7%20esp--idf--svc-2a2c30?style=flat-square">
  <img alt="Auswertung über OpenAI" src="https://img.shields.io/badge/Auswertung-OpenAI%20(eigener%20Schl%C3%BCssel)-2a2c30?style=flat-square">
  <img alt="Lizenz CC BY-NC 4.0" src="https://img.shields.io/badge/Lizenz-CC%20BY--NC%204.0-2a2c30?style=flat-square">
</p>

<p align="center">
  <a href="#selbst-bauen">Selbst bauen</a> ·
  <a href="#technische-daten">Technische Daten</a> ·
  <a href="#software">Software</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="https://github.com/Lupus-atque-Corvus/Cerebro/releases">Downloads</a>
</p>

---

## Was Cerebro ist

Cerebro ist ein kleines Gerät zum Umhängen, 40 × 54 × 17 mm groß, das Kunststoffgehäuse wiegt rund 12 g. Es nimmt Gedanken, Gespräche und Notizen auf, sobald du die orangefarbene REC-Taste drückst, und bestätigt mit einem kurzen Vibrationsimpuls. Die Aufnahme landet zuerst auf der microSD-Karte im Gerät. Wenn Cerebro im WLAN ist, schickt es die Aufnahme mit deinem eigenen OpenAI-Schlüssel zur Transkription und Einordnung an OpenAI, ohne PC dazwischen (siehe [Datenschutz](#datenschutz)). Ein PC-Host zum Sichern und Durchsuchen ist optional. Auf dem E-Paper-Display stehen danach die Dinge, die heute wichtig sind.

**Stand Dezember 2026:** Hardware Rev H ist konstruiert und als 3D-Druck-Passprobe bereit, die Firmware entsteht gerade. Die beschriebenen Funktionen sind das Ziel von Version 1.

Alles, was du zum Nachbauen brauchst, liegt in diesem Repository: Gehäuse als STL und STEP, Verdrahtung, Stückliste mit Bestellnummern und eine interaktive Schritt-für-Schritt-Bauanleitung mit 3D-Ansicht.

<table>
  <tr>
    <td width="33%"><img src="docs/bilder/explosion.png" alt="Explosionsansicht: Frontschale, Platine, Akku, Rückdeckel"></td>
    <td width="33%"><img src="docs/bilder/dock.png" alt="Cerebro in der Ladeschale mit 45-Grad-Neigung"></td>
    <td width="33%"><img src="docs/bilder/innen.png" alt="Platinenrückseite mit Verdrahtung, Vibrationsmotor und Ladekontakten"></td>
  </tr>
  <tr>
    <td align="center"><sub>Zwei Gehäuseteile, vier Schrauben</sub></td>
    <td align="center"><sub>Magnetisches Ladedock mit Pogo-Kontakten</sub></td>
    <td align="center"><sub>Verdrahtung direkt an J1, kein eigenes PCB nötig</sub></td>
  </tr>
</table>

## Auf einen Blick

| | |
|---|---|
| **Ein Knopf, eine Aufnahme** | REC seitlich, groß und gerillt: auch in der Jackentasche blind zu finden. HOCH und RUNTER auf der anderen Seite. |
| **Spürbare Rückmeldung** | Vibrationsmotor und Status-LED bestätigen Start und Stopp. Das E-Paper zeigt Ruhe-Inhalte, keine Menüs. |
| **Anzeige ohne Dauerstrom** | Das E-Paper hält sein Bild ohne Energie: Tagesbriefing, To-dos, Zeit der letzten Synchronisation. |
| **Du kontrollierst die Daten** | Aufnahmen liegen zuerst auf der microSD-Karte. Zur Auswertung gehen Ton und Text an OpenAI, nur mit deinem Schlüssel und nach deiner Bestätigung. Ohne Schlüssel verlässt nichts das Gerät. Details unter [Datenschutz](#datenschutz). |
| **Laden ohne Fummeln** | Gerät in die Ladeschale stellen, vier Magnete richten es aus, zwei Federkontakte laden. USB-C geht weiterhin. |
| **Robust zum Umhängen** | Gedichtetes Gehäuse gegen Staub und Spritzwasser, feste Öse unten links, Halskordel mit Sollbruch-Verbinder. |
| **Offen bis zur letzten Schraube** | CAD als Python-Code, alle Maße dokumentiert, Kaufteile mit Herstellernummer. |

## Technische Daten

| Bereich | Daten |
|---|---|
| Basis | Waveshare ESP32-S3-ePaper-1.54G, Variante mit Akku |
| Prozessor | ESP32-S3-PICO-1-N8R8, 2 × Xtensa LX7 bis 240 MHz, 8 MB Flash, 8 MB PSRAM |
| Funk | WLAN 2,4 GHz (802.11 b/g/n), Bluetooth 5 LE |
| Anzeige | 1,54" E-Paper, 200 × 200 px, Schwarz/Weiß/Rot/Gelb, aktive Fläche 27 × 27 mm |
| Audio | Codec ES8311 (I²S), ein MEMS-Mikrofon, Lautsprecher über Class-D-Verstärker NS4150B |
| Speicher | microSD (1-Bit-SDMMC) |
| Sensoren | Echtzeituhr PCF85063, Temperatur und Feuchte SHTC3 |
| Bedienung | 3 Seitentasten (HOCH, RUNTER, REC), rastender Ein/Aus-Schieber, Vibrationsmotor ERM Ø 8 mm, Status-LED hinter Lichtleiter |
| Energie | LiPo 3,7 V im Gehäuse, Laden mit 0,2 A über USB-C oder Pogo-Dock |
| Gehäuse | 40,0 × 54,2 × 17,4 mm, zweiteilig, PA12 (SLS) für den Prototyp; CNC-Aluminium geplant |
| Schutz | Ziel: staub- und spritzwassergeschützt, nicht zum Untertauchen |
| Ladeschale | 45°-Keil, ca. 52,4 × 43 × 37 mm, 4 Magnete, 2 Federkontakte, USB-C-Eingang |

Akkukapazität und Laufzeit sind noch nicht gemessen; Waveshare veröffentlicht die Kapazität nicht (Community-Angabe ca. 400 mAh).

## Selbst bauen

Die Bauanleitung führt in 23 Schritten durch sechs Phasen, mit Checklisten, Prüfpunkten, technischen Zeichnungen und einer drehbaren 3D-Ansicht der Baugruppe zu jedem Schritt. Fortschritt und Haken bleiben im Browser gespeichert.

**[Bauanleitung öffnen](docs/bauanleitung/index.html)**: Datei herunterladen und im Browser öffnen. Sie ist eine einzige HTML-Datei und funktioniert offline, auch auf dem Handy in der Werkstatt.

| Phase | Inhalt | Zeit |
|---|---|---|
| A · Vorbereitung | Teile bestellen, Werkzeug, Board vermessen (Prüfpunkt 0) | ca. 1,5 h plus Lieferzeit |
| B · Gehäuse drucken | 12 Druckteile, Nacharbeit, Passprobe (Prüfpunkt 1) | ca. 1 h plus Druck |
| C · Elektronik | J1 auslöten, Taster, Motortreiber, LED, Verdrahtung, Ladepfad, Messprotokoll (Prüfpunkt 2) | ca. 4 h |
| D · Montage | Frontschale, Platine, Rückdeckel, verschrauben, Öse und Kordel | ca. 2 h |
| E · Ladestation | Federkontakte, PTC, USB-C-Breakout, Magnete | ca. 1 h |
| F · Inbetriebnahme | Erststart, Ladetest, Startverhalten (Prüfpunkt 3), weiter zur Firmware | ca. 0,5 h |

**[Technische Zeichnungen (PDF)](hardware/rev-h/06_Zeichnungen/Cerebro_RevH_Zeichnungssatz.pdf)**: 20 Blätter nach ISO/DIN, Gesamtzeichnung mit Stückliste, Stromlaufplan, eine Fertigungszeichnung pro gefertigtem Teil, dazu STEP je Teil.

### Was du brauchst

- Lötstation mit feiner Spitze, Multimeter mit Durchgangsprüfer, Pinzette, Lupe, Messschieber
- Erfahrung mit SMD-Bauteilen der Größe 0603 und SOT-23 (freiverdrahtet)
- Zugang zu einem SLS-Druckdienst für das Gehäuse (PA12); Dock und Tasterböcke gehen per FDM

### Stückliste (Auszug)

| Teil | Hersteller-Nr. | DigiKey |
|---|---|---|
| Seitentaster, IP67, 160 gf | E-Switch TL6340AF160Q | 141-TL6340AF160QCT-ND |
| Vibrationsmotor ERM Ø 8 mm, 3 V | Vybronics VC0825B002F | 1670-VC0825B002F-ND |
| Zielkontakt (Gerät) | Mill-Max 3024-0-01-15-00-00-03-0 | ED90524-ND |
| Federkontakt (Dock) | Mill-Max 0906-2-15-20-75-14-11-0 | ED8182-ND |
| MOSFET | AO3400A | 785-1000-1-ND |
| Freilaufdiode | 1N4148W-7-F | 1N4148W-FDICT-ND |
| Schottky-Diode | B5819W-TP | B5819W-TPMSCT-ND |
| LED weiß 0603 | Lite-On LTW-C191TS5 | 160-1724-1-ND |
| PTC 0,5 A (1812) | Bourns MF-MSMF050-2 | MF-MSMF050-2CT-ND |
| USB-C-Breakout mit 5,1 kΩ an CC | Adafruit 4090 | 1528-2873-ND |

Die vollständige Liste mit Mengen, Reserve, allen DigiKey-Nummern zum Kopieren und den Teilen, die es nicht bei DigiKey gibt, steht in der Bauanleitung (Schritt 2).

### Pinbelegung der Zusatzelektronik (J1)

| J1 | Signal | Funktion |
|---|---|---|
| 1 | GPIO1 | Taste HOCH |
| 3 | GPIO2 | Taste RUNTER |
| 5 | GPIO3 | Taste REC |
| 4 | 3V3 | Motor +, LED |
| 6 | GND | Masse |
| 11 | GPIO43 | Status-LED, aktiv LOW |
| 12 | GPIO44 | Gate des Motortreibers AO3400A |
| 2, 7, 8, 9, 10 | VSYS, USB D−/D+, I²C | **nicht anschließen** |

Pin 1 von J1 ist im Modell oben an der Platinenkante angenommen. Vor dem Löten am Siebdruck prüfen.

## Repository

```
Cerebro/
├── README.md
├── docs/
│   ├── bauanleitung/index.html     Interaktive Bauanleitung (offline, eine Datei)
│   ├── bilder/                     Renderings für diese Seite
│   └── planung/                    Projektübersicht, Gehäuse-Datenpaket, Konzepte, Funktionskatalog (PDF)
└── hardware/
    └── rev-h/
        ├── README.md               Gesamtdokumentation Rev H: Maße, Teile, Verdrahtung, Prüfungen
        ├── 01_Druckteile_STL/      12 druckfertige Teile
        ├── 02_Alle_Bauteile_STL/   komplette Baugruppe inkl. Kaufteile und Dock
        ├── 03_STEP/                Baugruppe mit Dock als STEP
        ├── 04_Viewer/              3D-Viewer (HTML) und Leitungsmodell
        ├── 05_Quellcode/           CadQuery-Skripte, Kollisions- und Anforderungsprüfung
        └── 06_Zeichnungen/         Zeichnungssatz (PDF), STEP je Teil
```

Das Gehäuse ist parametrischer Python-Code (CadQuery). Neu erzeugen: Ordner `out/` anlegen, `gehaeuse_revE.py`, dann `gehaeuse_revH.py` ausführen; `checkH.py` prüft alle Teile und Leitungen auf Kollision.

## Software

Cerebro teilt die Arbeit: Das Gerät nimmt auf, puffert und überträgt. Erkennung, Auswertung und Gedächtnis laufen auf dem Host.

Funktionen, Bedienung, Schnittstellen und Meilensteine stehen in der **[Software-Spezifikation](docs/software/spezifikation.md)**.

```
 Cerebro (ESP32-S3)                 Host (PC / Heimserver)              Companion
 ─────────────────                  ──────────────────────              ─────────
 Tasten, Vibration, LED   ──WLAN──▶  Upload-Schnittstelle        ──▶   Handy-App
 Audio 16 kHz mono                   Transkription (whisper.cpp)        Web-Oberfläche
 microSD-Puffer                      Zusammenfassung, Aufgaben
 E-Paper-Seiten          ◀──────────  Suche, Tagesbriefing
```

| Crate | Aufgabe |
|---|---|
| `cerebro-core` | Zustandsautomat, Ringpuffer, Dateinamen; `no_std`, auf dem PC testbar |
| `cerebro-proto` | Gemeinsame Typen für Upload, BLE-Steuerung, Status |
| `cerebro-fw` | Firmware auf `esp-idf-svc`: Treiber, Aufnahme, microSD, WLAN-Sync, OTA |
| `cerebro-epd` | Treiber für das 4-Farben-Panel |
| `cerebro-host` | Server: Empfang, Transkription, Auswertung, Suche |

Toolchain:

```sh
cargo install espup --locked && espup install
. $HOME/export-esp.sh
cargo install cargo-generate ldproxy espflash
cargo generate esp-rs/esp-idf-template cargo   # MCU: esp32s3
```

Wichtig für die Firmware: GPIO17 sofort nach dem Start auf HIGH setzen und im Deep-Sleep halten, sonst schaltet das Board im Akkubetrieb ab. Das E-Paper braucht im Ruhezustand mindestens 180 s zwischen zwei Refreshs; während aktiver Bedienung dürfen Refreshs direkt aufeinander folgen (Einzelheiten in `CLAUDE.md` und der Spezifikation, Abschnitt 2.3).

## Roadmap

- [x] Gehäuse Rev H: CAD, Kollisionsprüfung, Ladeschale, Öse
- [x] Verdrahtung, Stückliste, interaktive Bauanleitung
- [ ] Board vermessen und Annahmen bestätigen (Pin 1, Akku, VBUS-Punkt)
- [ ] Passprobe im 3D-Druck (Gate 2) und 10 Minuten Aufnahme auf microSD
- [ ] Firmware-MVP: Tasten, Vibration, Abschalten über den Schieber, WLAN-Upload
- [ ] Host: Transkription und Auswertung, Handy-App und Web-Oberfläche
- [ ] CNC-Aluminium-Gehäuse mit Antennenfenster
- [ ] Version 2: eigenes Mainboard und größeres E-Paper

## Datenschutz

Cerebro wertet Aufnahmen nicht lokal aus. Sobald du einen OpenAI-Schlüssel auf der Einrichtungsseite des Geräts gespeichert und den Hinweis dort bestätigt hast, gilt:

- **Ton und Text verlassen das Gerät.** Jede Aufnahme geht zur Transkription an OpenAI (`gpt-transcribe`), der Text zur Einordnung in Aufgaben und Termine ebenfalls (`gpt-6-luna`). Wie OpenAI die Daten aufbewahrt und verwendet, regeln dessen Bedingungen für die API; lies sie vor der Nutzung.
- **Der Schlüssel liegt unverschlüsselt im Gerät** (NVS-Speicher). Wer das Gerät hat und den Flash ausliest, kommt an ihn. Lege deshalb im OpenAI-Konto ein Kostenlimit und einen eigenen Schlüssel nur für Cerebro an und widerrufe ihn bei Verlust.
- **Kosten** entstehen bei dir, bei OpenAI. Das Gerät zählt Aufnahmeminuten und schätzt die Kosten des Monats; die Zahl steht auf der Einrichtungsseite und ist nur ein Anhaltswert.
- **Ohne Schlüssel** bleibt alles auf der Karte. Der Schlüssel lässt sich auf der Einrichtungsseite oder über die Konsole (`schluessel -`) löschen.
- **Aufnahmen anderer Personen** ohne deren Wissen sind in Deutschland strafbar (siehe unten). Wer sie danach an OpenAI schickt, gibt sie zusätzlich an Dritte weiter.

Das ist keine Rechtsberatung.

## Sicherheit und Recht

- LiPo-Akkus nie kurzschließen, knicken, durchbohren oder anlöten. Beim Löten am Board ist der Akku immer abgezogen.
- Die Halskordel bekommt immer einen Sollbruch-Verbinder.
- Nichtöffentlich gesprochene Worte dürfen in Deutschland nicht unbefugt aufgenommen werden (§ 201 StGB). Cerebro zeigt jede Aufnahme an; hol dir die Zustimmung aller Beteiligten. Das ist keine Rechtsberatung.

## Mitmachen

Fragen, Fotos deines Nachbaus und Verbesserungen sind willkommen: als Issue oder Pull Request. Messwerte vom echten Board (Akkumaße, Pin 1 von J1, Laufzeit) helfen allen Nachbauern besonders.

## Lizenz

Cerebro © 2026 Lupus-atque-Corvus · [CC BY-NC 4.0](LICENSE)

Jeder darf Cerebro nachbauen, verändern und weitergeben, mit Nennung des Urhebers und gekennzeichneten Änderungen. Niemand darf Cerebro als eigenes Werk ausgeben oder Cerebro, Nachbauten oder veränderte Fassungen verkaufen. Die Lizenz gilt für Hardware, Dokumentation und Quellcode.

Details, Vorlage zur Urhebernennung und fremde Bestandteile (three.js, GSAP, Schriften, Waveshare-Boarddaten): [NOTICE.md](NOTICE.md).
