# Cerebro: Software-Spezifikation

Stand 11.12.2026 · Version 0.1 · Grundlage für die Umsetzung mit Claude Code

Markierungen: **Entschieden** gibt eine Festlegung von Traum wieder. **Vorschlag** ist eine Einschätzung und gilt als Arbeitsannahme, bis Traum sie bestätigt oder ändert. Offene Punkte stehen in Abschnitt 11.

## 1. Ziel

Cerebro nimmt Gedanken per Tastendruck auf, speichert sie offline auf der microSD-Karte und übergibt sie im WLAN an den Host auf Traums PC. Der Host schreibt mit, ordnet ein, beantwortet Fragen zu alten Aufnahmen und erstellt Briefings. Das Gerät spielt Antworten und Briefings über den Lautsprecher ab und zeigt Ruhe-Inhalte auf dem E-Paper.

Vorbild für den Funktionsumfang ist Pala Note 2.0 (Funktionsübersicht vom 08.12.2026). Dazu kommen Plugins und ein einfaches Gerätemenü.

## 2. Funktionsumfang

### 2.1 Übernommen von Pala Note (Entschieden)

| Funktion | Gerät | Host |
|---|---|---|
| Aufnahme per Taste, auch ohne WLAN | Audio 16 kHz mono auf microSD | |
| Zeitstempel-Marker während der Aufnahme | Marker in den Metadaten | Marker im Transkript sichtbar |
| Lange Aufnahmen | fortlaufend auf SD, kein Zeitlimit außer Speicher | |
| WLAN-Sync, bis zu 5 Netze | Netze in NVS, Upload wartender Aufnahmen | Empfang |
| Transkription | | lokal mit whisper.cpp |
| Automatische Einordnung: Aufgabe, Termin, Erinnerung | | KI-Backend |
| Manuelle Tags (Pala Classic) | über Plugins, siehe 2.2 | |
| Frage an frühere Aufnahmen, Antwort gesprochen | Frage aufnehmen, Antwort abspielen | Suche, KI-Antwort, Sprachausgabe |
| Tages- und Wochenbriefing, gesprochen | abspielen, Kurzfassung auf dem E-Paper | erzeugen |
| Web-Ansicht: Suche, Audio anhören und herunterladen, Aufgaben, Kalender | | Web-Oberfläche auf dem PC |

Unterschied zu Pala Note: Die Web-Ansicht läuft auf dem PC, nicht auf dem Gerät. Das Gerät bietet nur ein Einrichtungsportal für WLAN und Host-Kopplung.

### 2.2 Erweiterung: Plugins und Gerätemenü (Entschieden, Ausgestaltung Vorschlag)

Wunsch von Traum: Über die Web-Anbindung lassen sich später neue Arten des Festhaltens als Plugins hinzufügen; am Gerät wählt ein einfaches Menü sie aus.

Auslegung (Vorschlag, bitte bestätigen): Ein Plugin ist eine Aufnahmeart mit eigener Auswertung, zum Beispiel „Einkaufsliste“, „Trainingslog“, „Tagebuch“ oder „Idee für Projekt X“. Das Gerät kennt nur Name, Ansage und Grenzen des Plugins. Was mit dem Transkript passiert (Anweisung an die KI, Ausgabeformat, Ziel wie Aufgabenliste, Markdown-Datei oder Webhook), liegt allein auf dem Host.

Folgen:
- Neue Plugins brauchen kein Firmware-Update. Der Host liefert beim Sync ein Manifest, das Gerät baut daraus das Menü.
- Die automatische Einordnung aus 2.1 ist das Standard-Plugin „Auto“.
- Manuelle Tags sind Plugins mit fester Kategorie.
- Systemeinträge im Menü (WLAN-Einrichtung, Synchronisieren, Akkustand, Anzeige drehen) sind fest in der Firmware.

Manifest (Vorschlag):

```json
{
  "version": 3,
  "standard": "auto",
  "plugins": [
    { "id": "auto", "name": "Auto", "ansage": "plugins/auto.wav" },
    { "id": "einkauf", "name": "Einkaufsliste", "ansage": "plugins/einkauf.wav", "max_dauer_s": 60 },
    { "id": "training", "name": "Trainingslog", "ansage": "plugins/training.wav" }
  ]
}
```

### 2.3 Menü trotz langsamem Display (Vorschlag)

Das G-Panel braucht 15 bis 20 s pro Refresh, Waveshare verlangt mindestens 180 s zwischen zwei Refreshs. Ein Menü, das bei jedem Tastendruck das Bild ändert, ist damit nicht bedienbar. Deshalb:

- Das Menü wird gesprochen: Beim Blättern spielt das Gerät die Ansage des Eintrags (WAV vom Host, per Text-to-Speech erzeugt). Ohne Ansage-Datei: Tonfolge plus Vibrationspulse in Anzahl der Position (bis 5).
- Das Display zeigt optional eine statische Menüseite mit nummerierten Einträgen, höchstens einmal beim Öffnen und nur, wenn die 180-s-Regel es erlaubt.
- Das Menümodell in `cerebro-core` ist unabhängig von der Ausgabe. Fällt die Wahl auf das Schwarz/Weiß-Board (0,3 s Teil-Refresh), rendert dasselbe Modell auf dem Display.

## 3. Bedienung

### 3.1 Bedienelemente laut Hardware Rev H

| Element | GPIO | Lage |
|---|---|---|
| HOCH | GPIO1 | links oben |
| RUNTER | GPIO2 | links unten |
| REC | GPIO3 | rechts, groß, gerillt |
| Ein/Aus-Schieber | GPIO18 (PWR) | rechts unten, rastend |
| Vibrationsmotor | GPIO44 (Gate AO3400A) | innen |
| Status-LED | GPIO43, aktiv LOW | Lichtleiter oben rechts |

### 3.2 Gesten (Vorschlag)

Erkennung: kurz unter 400 ms, lang ab 600 ms gehalten, doppelt bei zwei kurzen Drücken innerhalb von 350 ms. Entprellung 30 ms. Alle Zeiten sind Konstanten in `cerebro-core`.

**Ruhezustand**

| Geste | Wirkung |
|---|---|
| REC kurz | Aufnahme starten mit dem Standard-Plugin |
| REC halten | Frage stellen, solange gehalten (Push-to-talk); Loslassen sendet die Frage |
| HOCH kurz | Tagesbriefing abspielen |
| HOCH doppelt | Wochenbriefing abspielen |
| HOCH lang | jetzt synchronisieren |
| RUNTER kurz | Menü öffnen |
| RUNTER lang | Status ansagen: Akku, wartende Aufnahmen, WLAN |

**Aufnahme läuft**

| Geste | Wirkung |
|---|---|
| REC kurz | Aufnahme beenden und speichern |
| HOCH kurz | Marker setzen |
| RUNTER kurz | Pause und Fortsetzen |

**Menü**

| Geste | Wirkung |
|---|---|
| HOCH, RUNTER | blättern, Eintrag wird angesagt |
| REC kurz | einmalig mit diesem Plugin aufnehmen; danach gilt wieder das Standard-Plugin |
| REC lang | dieses Plugin als Standard setzen |
| 10 s ohne Eingabe | Menü schließen |

**Wiedergabe (Antwort, Briefing, Ansage)**: jede Taste bricht ab.

### 3.3 Rückmeldung (Vorschlag)

| Ereignis | Vibration | LED | Ton |
|---|---|---|---|
| Aufnahme startet | 1 × 80 ms | an, solange aufgenommen wird | kurzer Ton |
| Marker | keine (Motor stört das Mikrofon) | 2 × kurz aus | keiner |
| Aufnahme gespeichert | 2 × 60 ms | aus | |
| Frage gesendet | 1 × 60 ms | blinkt bis zur Antwort | |
| Fehler (keine Karte, Karte voll, kein WLAN bei Frage) | 1 × 400 ms | 3 × schnell | Fehlerton |
| Akku unter 15 % | 3 × 60 ms beim Aufwachen | | |

Rechtlicher Rahmen: Eine laufende Aufnahme muss erkennbar sein (§ 201 StGB). Die LED leuchtet deshalb während jeder Aufnahme, auch bei Fragen; das ist nicht abschaltbar. Das ist keine Rechtsberatung.

Motor und Mikrofon: Während einer Aufnahme vibriert der Motor nicht. Startpuls und Aufnahmebeginn liegen mindestens 150 ms auseinander.

## 4. Betrieb auf dem unmodifizierten Board

Anforderung von Traum: Die Software läuft schon jetzt auf dem Board ohne Zusatzelektronik. Nach dem Einlöten von Tasten, Motor und LED funktioniert alles ohne Codeänderung.

Lösung (Vorschlag):

1. **Alle Pins sind von Anfang an aktiv.** GPIO1, 2 und 3 laufen als Eingänge mit internem Pull-up. Ohne Taster bleiben sie HIGH, also „nicht gedrückt“. GPIO43 (LED) und GPIO44 (Motor) werden als Ausgänge getrieben; ohne angeschlossene Teile hat das keine Wirkung.
2. **BOOT-Taster (GPIO0) als Ersatz-REC.** Nach dem Start ist GPIO0 ein normaler Eingang. Die Firmware wertet ihn genauso aus wie REC. Die Zuordnung bleibt auch nach dem Umbau aktiv, schadet nicht und dient als Notbedienung.
3. **Virtuelle Tasten über die serielle Konsole.** Zeilen wie `hoch`, `runter`, `rec`, `rec lang`, `hoch doppelt` erzeugen dieselben Ereignisse wie echte Tasten. So lassen sich Menü und Briefings ohne HOCH und RUNTER testen.
4. **Einschaltlogik als Einstellung.** `einschalter = taster | schieber`, gespeichert in NVS, umschaltbar über die Konsole:
   - `taster` (unmodifiziertes Board): PWR ist ein Taster. Einschalten per PWR, Ausschalten durch PWR 2 s halten.
   - `schieber` (Rev H): Der Schieber hält PWR in Stellung EIN gedrückt. Meldet GPIO18 länger als 200 ms „losgelassen“, fährt die Firmware herunter und gibt GPIO17 frei.
5. **Konsole nur über USB-Serial-JTAG.** GPIO43 und GPIO44 sind UART0. Die Konsole darf UART0 nicht benutzen.

Bekannte Einschränkungen, am Board geprüft in F0 (12.12.2026):
- GPIO3 teilt die Leitung mit der grünen Onboard-LED und ist ein Strapping-Pin. Gemessen: Mit internem Pull-up liest die Firmware beim Start (rund 3,6 s nach dem Reset) und im Betrieb sauber HIGH; den Strapping-Pegel im Moment des Resets belegt das nicht. Ob die LED beim Drücken leuchtet, lässt sich erst mit eingelötetem REC-Taster prüfen.
- PWR (GPIO18): gemessen gedrückt = LOW, losgelassen = HIGH. Beim Drücken und nach dem Loslassen gab es einzelne kurze Wechsel (130 bis 240 ms). Ob das Prellen ist oder kurzes Nachdrücken, ist offen; F1 prüft das bei der Entprellung, bevor die 200-ms-Schwelle der Einschaltlogik `schieber` gilt.
- Nach dem Abziehen von USB lief das Board im Akkubetrieb ohne Reset weiter (GPIO17 HIGH). Kaltstart aus dem Akkubetrieb (Akkustecker ab und an, PWR 2 s halten) bestanden: Das Board lief rund 2,5 Minuten im Akkubetrieb, bis USB dazukam, insgesamt mindestens 243 s ohne Reset. Mit USB-Versorgung bleibt es vermutlich auch bei GPIO17 LOW an; Ausschalten nur im Akkubetrieb testen.
- GPIO17 geht erst rund 0,56 s nach dem Reset auf HIGH (ROM, Bootloader, PSRAM-Test vor `main()`). Vermutlich muss PWR beim Einschalten mindestens so lange gedrückt bleiben; die Mindestdauer ist nicht gemessen, 2 s Halten hat funktioniert. Ein erster Versuch mit kurzem Tippen blieb vermutlich deshalb erfolglos (nicht sicher belegt). Ob der PSRAM-Test entfallen soll, um die Zeit zu verkürzen, entscheidet F8.
- Die Status-LED (GPIO43) flackert bei jedem Reset, weil das ROM sein Bootlog auf UART0 ausgibt. Beim Einschalten und nach einem Chip-Reset ließe sich das nur per eFuse abschalten, vorerst hingenommen, siehe Issue #7. Nach dem Wecken aus dem Deep-Sleep lässt es sich ohne eFuse mit `esp_deep_sleep_disable_rom_logging()` unterdrücken; das gehört zu F8.
- GPIO44 (Motor-Gate) liegt nach jedem Reset bis zum Start der Firmware auf internem Pull-up (etwa 45 kΩ). Gegen den ursprünglichen 100-kΩ-Gate-Pulldown ergab das etwa 2,3 V am Gate, über der Schwellspannung des AO3400A; der Motor hätte nach jedem Reset etwa 0,56 s laufen können (ROM, Bootloader, PSRAM-Test). Seit 12.12.2026 sieht Rev H 4,7 kΩ vor, das Gate bleibt bei etwa 0,31 V. Die Firmware setzt GPIO44 trotzdem als Erstes LOW und muss ihn ab F8 im Deep-Sleep LOW ohne Pull-up halten (sonst rund 66 µA).

## 5. Architektur

```
 Cerebro (ESP32-S3)                       Host (Traums PC)                      Companion
 ──────────────────                       ────────────────                      ─────────
 Tasten, Vibration, LED, Ton    ──WLAN──▶  Empfang und Ablage (SQLite)    ──▶  Web-Oberfläche
 Audio 16 kHz mono auf microSD             Transkription (whisper.cpp)          später Handy-App
 Menü, Plugins aus Manifest      ◀───────  KI-Backend (Claude-API oder Ollama)
 E-Paper-Seiten, Antworten (WAV)           Sprachausgabe (lokale TTS)
                                           Plugins, Briefings, Suche
```

### 5.1 Crates

| Crate | Aufgabe | Läuft auf |
|---|---|---|
| `cerebro-core` | Gestenerkennung, Zustandsautomat, Menümodell, Plugin-Manifest, Dateinamen, Metadaten, Rückmeldemuster; kein Hardwarezugriff; `no_std` mit `alloc` | Gerät und PC, `cargo test` |
| `cerebro-proto` | Typen und Serialisierung für Upload, Manifest, Status | Gerät und Host |
| `cerebro-fw` | Firmware auf `esp-idf-svc`: Treiber, Aufnahme, SD, WLAN, Sync, Energie, OTA | Gerät |
| `cerebro-epd` | Treiber für das G-Panel (JD79660AA), später Schwarz/Weiß | Gerät |
| `cerebro-host` | Server, Pipeline, Web-Oberfläche, Plugin-Verwaltung | PC |

Ordner (Vorschlag): `software/` mit einem Cargo-Workspace für `cerebro-core`, `cerebro-proto` und `cerebro-host`. `software/firmware/` ist ein eigenes Cargo-Projekt mit eigener `rust-toolchain.toml` (Kanal `esp`) und `.cargo/config.toml`, das `cerebro-core` und `cerebro-proto` per Pfad einbindet. Grund: Die Firmware braucht das Ziel `xtensa-esp32s3-espidf` mit `build-std`, der Host nicht.

### 5.2 Hardware-Schicht der Firmware

Jede Peripherie steckt hinter einem Trait, die Anwendungslogik kennt nur die Traits:

| Trait | Implementierung |
|---|---|
| `Eingabe` | GPIO1, 2, 3, BOOT, PWR, serielle Konsole; liefert Rohereignisse an die Gestenerkennung in `cerebro-core` |
| `Haptik` | LEDC-PWM auf GPIO44 |
| `Statuslicht` | GPIO43, aktiv LOW |
| `Audio` | ES8311 über I²C und I²S; Aufnahme und Wiedergabe; Verstärker über GPIO42 |
| `Speicher` | microSD über SDMMC 1-Bit, FAT |
| `Anzeige` | `cerebro-epd` |
| `Uhr` | PCF85063 |
| `Energie` | GPIO17 Power-Hold, GPIO18, Akkuspannung an GPIO4, Deep-Sleep |
| `Netz` | WLAN, HTTP-Client, Einrichtungsportal |

## 6. Ablage auf der microSD (Vorschlag)

```
/cerebro/
  aufnahmen/2026-12-11/20261211-193012-a1b2.wav
  aufnahmen/2026-12-11/20261211-193012-a1b2.json
  eingang/manifest.json
  eingang/plugins/*.wav
  eingang/seiten/*.bin
  eingang/briefing-tag.wav
  eingang/briefing-woche.wav
  eingang/antworten/*.wav
```

Format zuerst WAV, 16 kHz, 16 Bit, mono (115,2 MB je Stunde). Opus folgt nach Strommessung.

Metadaten je Aufnahme:

```json
{
  "id": "20261211-193012-a1b2",
  "start": "2026-12-11T19:30:12+01:00",
  "dauer_ms": 48210,
  "art": "notiz",
  "plugin": "auto",
  "marker_ms": [12040, 30115],
  "pausen_ms": [[20000, 24500]],
  "sync": "wartet"
}
```

`art` ist `notiz` oder `frage`. `sync` ist `wartet`, `gesendet` oder `bestaetigt`. Gelöscht wird nur nach `bestaetigt` und erst, wenn der Platz knapp wird.

WLAN-Zugangsdaten und das Host-Token liegen in NVS, nie auf der Karte und nie im Repository.

## 7. Schnittstelle Gerät und Host (Vorschlag)

Vorbild open-plaud. Alle Anfragen tragen `Authorization: Bearer <token>`; das Token entsteht bei der Kopplung im Einrichtungsportal.

| Anfrage | Zweck |
|---|---|
| `POST /v1/recordings` | Aufnahme hochladen: WAV und Metadaten-JSON; Antwort `201` mit Host-ID |
| `POST /v1/questions` | Frage hochladen; Antwort enthält die Antwort-WAV oder `202` mit Abfrage-URL |
| `GET /v1/device/state?manifest=<version>` | Manifest, Liste neuer Seiten und Audiodateien, aktuelle Zeit |
| `GET /v1/files/<pfad>` | einzelne Datei aus dem Eingang laden |
| `POST /v1/device/status` | Akku, freier Speicher, Firmware-Version |

Host-Adresse zuerst fest eingestellt (IP des PCs im Heimnetz), später per mDNS `_cerebro._tcp`.

Display-Seiten rendert der Host als fertige 200 × 200-Bilder in 2 Bit je Pixel (10 000 Byte). Das Gerät überträgt sie nur ins Panel. Eine Statusseite (Zeit, Akku, wartende Aufnahmen) zeichnet das Gerät selbst mit `embedded-graphics`.

## 8. Host auf dem PC (Vorschlag)

- Server in Rust (axum), Datenbank SQLite mit Volltextsuche (FTS5), Ablage der Audiodateien im Dateisystem.
- Transkription lokal mit whisper.cpp; Sprache Deutsch, Englisch automatisch erkannt.
- KI-Backend als austauschbare Schnittstelle:
  - **Claude-API**: Einordnung, Antworten, Briefings, Plugin-Auswertung. Braucht einen eigenen API-Schlüssel; Abrechnung nach Verbrauch, nicht im Claude-Abo enthalten. Einsatz nur mit ausdrücklichem OK von Traum.
  - **Ollama**: lokal, ohne Kosten, ohne Cloud.
- Sprachausgabe lokal (zum Beispiel Piper mit deutscher Stimme) erzeugt Antworten, Briefings und Plugin-Ansagen als WAV, 16 kHz mono.
- Web-Oberfläche: Suche, Audio anhören und herunterladen, Aufgaben, Kalender, Plugins anlegen und bearbeiten.
- Briefings: Tagesbriefing täglich zu einer festen Uhrzeit, Wochenbriefing sonntags, beide auch auf Abruf.

Hinweis: Die README verspricht „Keine Cloud“. Mit der Claude-API verlassen Transkripte den PC. Die README muss das ehrlich angeben, sobald die Claude-API genutzt wird.

## 9. Energie (Vorschlag)

- GPIO17 sofort nach dem Start auf HIGH, im Deep-Sleep halten.
- Ruhezustand: Deep-Sleep, Wecken per ext1 ANY_LOW auf GPIO1, 2, 3 und GPIO0; GPIO18 je nach Einschaltlogik; RTC-Interrupt (GPIO5) für Briefing-Zeit und Sync-Fenster.
- WLAN nur für den Sync an, danach aus. Sync bei Aufnahmeende, auf Abruf und stündlich, wenn Aufnahmen warten.
- Akkuspannung an GPIO4 über Teiler 200 kΩ / 200 kΩ, also Messwert mal 2.

## 10. Meilensteine (Reihenfolge laut Traum: Firmware zuerst)

Jeder Meilenstein ist ein eigener Branch und ein eigener Pull Request. Logik in `cerebro-core` bekommt Unit-Tests; Hardware-Teile bekommen ein Prüfprotokoll mit Log-Auszug vom Board.

| Nr. | Inhalt | Fertig, wenn |
|---|---|---|
| F0 | Toolchain auf Windows, Projektgerüst, Power-Hold GPIO17, Log über USB-Serial-JTAG, Pegel von GPIO0, 1, 2, 3, 18 und Akkuspannung im Log | Board startet im Akkubetrieb, bleibt an, Log zeigt alle Pegel |
| F1 | Gestenerkennung und Zustandsautomat in `cerebro-core`, Eingabe-Trait mit BOOT, GPIO1 bis 3 und Konsole, Einschaltlogik `taster`/`schieber` | Tests grün; Gesten über BOOT und Konsole erscheinen im Log |
| F2 | Haptik (GPIO44), Statuslicht (GPIO43), Töne über ES8311 und Verstärker | Rückmeldemuster aus 3.3 laufen; Ton hörbar |
| F3 | Aufnahme: ES8311-ADC, I²S 16 kHz mono, WAV auf SD, Metadaten, Marker, Pause, RTC-Zeit | 10 Minuten Aufnahme ohne Aussetzer auf der Karte, am PC abspielbar |
| F4 | E-Paper-Treiber G-Panel, Statusseite, Bild aus Datei, 180-s-Regel, Drehung um 180° | Statusseite erscheint; Teil-Refresh getestet und Ergebnis dokumentiert |
| F5 | WLAN mit bis zu 5 Netzen, Einrichtungsportal, Upload, Manifest und Dateien laden; dazu ein Test-Empfänger in `cerebro-host` | Aufnahme landet auf dem PC; Manifest wird geladen |
| F6 | Frage per REC halten, Antwort und Briefings abspielen | Frage geht hin, Test-Antwort-WAV wird abgespielt |
| F7 | Menü und Plugins aus dem Manifest, Ansagen | Plugin wählen, aufnehmen, Plugin-ID steht in den Metadaten |
| F8 | Deep-Sleep, Wecken, Herunterfahren, Akkuwarnung | Ruhestrom gemessen und dokumentiert |
| F9 | OTA-Update über den Host | neue Firmware per WLAN eingespielt |

Danach der Host: H1 Empfang und Ablage, H2 Transkription, H3 KI-Backend und Einordnung, H4 Fragen, H5 Briefings und Sprachausgabe, H6 Web-Oberfläche mit Plugin-Verwaltung.

## 11. Offene Entscheidungen

| Punkt | Vorschlag |
|---|---|
| Plugin-Auslegung aus 2.2 | wie beschrieben |
| Gesten aus 3.2 | wie beschrieben |
| KI-Backend zum Start | Ollama für die Entwicklung, Claude-API nach OK und mit Kostenlimit |
| Display: G-Panel oder Schwarz/Weiß | nach dem Teil-Refresh-Test in F4 |
| Aufnahmeformat | WAV, Opus nach Messung |
| Companion-App | Modul in TRAUM oder eigene App, nach H6 |

## Quellen

- Pala Note: Funktionen, Unterschiede und Bedienung (Zusammenfassung vom 08.12.2026)
- Cerebro Projektübersicht vom 08.12.2026 (`docs/planung/`)
- Hardware Rev H, Gesamtdokumentation (`hardware/rev-h/README.md`)
- Konzeptsammlung Rev 0.4 und Gehäuse-Datenpaket Rev 1.1 (`docs/planung/`)
