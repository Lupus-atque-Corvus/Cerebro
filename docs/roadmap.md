# Cerebro: Roadmap

Stand 23.12.2026. Einzige Liste für Reihenfolge und Stand aller Arbeiten; ersetzt `docs/software/fortschritt.md`. Was eine Funktion tun soll, steht in der [Spezifikation](software/spezifikation.md), hier steht, **wann** und **in welchem Schritt**.

## Auftrag (Traum, 21.12.2026)

1. Alle Stände überarbeiten: Altes, Überholtes und Unbenötigtes löschen oder archivieren, im Repository und auf dem PC.
2. Hardware neu denken: Das neue Display (S/W-Board) wird **quer** genutzt. Statt Bauteile einzeln freizuverdrahten, kommt **eine Zusatzplatine**, die auf das Waveshare-Board gesteckt wird und alles trägt: Tasten (auch die bisher auf der Hauptplatine), Vibrationsmotor, LED, Ein/Aus, Ladekontakte für das Dock. Ziel ist ein **größerer Akku**. Ladestation mit Pogo-Pins und Magneten mitdenken, Software mitdenken.
3. Eine große Roadmap, Schritt für Schritt: **erst Hardware, dann Software, dann Gehäuse, dann Website** für das fertige Produkt. Android- und iOS-App und die Web-Oberfläche nicht vergessen. Eigene Punkte ergänzen, recherchieren.
4. Freigabe: Für die Schritte dieser Roadmap braucht es keine erneute Bestätigung. Ausgenommen bleiben nach den Organisations- und Projektregeln Ausgaben (Bestellungen, Abos, kostenpflichtige Dienste, echte OpenAI-Aufrufe); sie stehen unten als „braucht OK“.

## Spielregeln

- Jede Zeile mit Kennung ist ein eigener Branch und ein eigener Pull Request. Branch-Präfixe: `hw/`, `fw/`, `core/`, `host/`, `app/`, `case/`, `web/`, `docs/`.
- **Fertig** heißt: Build und Tests grün, Ergebnis im PR, bei Hardware ein Prüfprotokoll mit Log-Auszug oder Messwert vom Board, Spezifikation und diese Roadmap im selben PR nachgeführt.
- Status: **erledigt**, **in Arbeit**, **offen**, **wartet** (auf Lieferung, Messung oder ein OK).
- Eine Zeile nach der anderen, in der Reihenfolge der Phasen. Was nur auf etwas Externes wartet, wird übersprungen und später aufgenommen.

## Leitentscheidungen für Rev K (22.12.2026)

Rev K ersetzt Rev J, bevor Rev J gebaut wurde. Einzelheiten, Zahlen und Quellen in [`hardware/rev-k/README.md`](../hardware/rev-k/README.md). Wo unten noch Rev J, Querformat oder S/W-Board steht, gilt diese Tabelle.

| Punkt | Festlegung |
|---|---|
| Basis | das vorhandene Waveshare ESP32-S3-ePaper-1.54G; das S/W-Board ist abbestellt |
| Display | Good Display GDEY029T94, 2,9 Zoll, 296 × 128, Schwarz/Weiß, SSD1680 |
| Lage | **hochkant**, USB-C oben, auch im Dock |
| Aufbau | Akku neben der Hauptplatine (900 mAh), J1 entfernt, Zusatzplatine flach und mit Kabel verbunden, 41,3 × 92,7 × 14,4 mm |
| Bedienung | HOCH, RUNTER, REC und LED an der rechten Kante, Ein/Aus-Schieber oben |
| Haptik und LED | DRV2605L mit LRA an I²C; LED auf GPIO44, VBUS-Erkennung auf GPIO43 (behebt Issue #7) |
| Ruhezustand | GPIO17 im Deep-Sleep LOW, sobald eine Messung zeigt, dass der Schieber allein hält; REC halten bis Vibration startet die Aufnahme |
| Dock | nur laden, Federstifte und Magnete an der Unterkante |
| PC-Host | läuft aus, wird entfernt, sobald Plugins in der Web-Ansicht bearbeitbar sind (S13) |
| Handy-App | entsteht im Repo TRAUM_OS; einmal per PIN koppeln, danach eigener, am Gerät widerrufbarer Schlüssel |
| Fragen | REC halten (im wachen Zustand); Antworten nennen ihre Quellen |

Neu auf dem Plan (22.12.2026): Abhaken per Sprache (nach S4 und S5), Einrichtung per USB beim Flashen, Suche nach Bedeutung als zuschaltbare Option (Standard aus, kostet je Aufnahme und Frage).

---

## Phase 0: Aufräumen

| Kennung | Aufgabe | Ergebnis | Status |
|---|---|---|---|
| P0.1 | Repository aufräumen | Rev H, alte Planung, Display-Auftrag, WebView-App nach `archiv/`; Prüfprotokolle gebündelt; Waveshare-Dateien aus Git genommen (Lizenz); Designer-Ergebnis ins Repo; README und Spezifikation auf den Stand gebracht | erledigt (21.12.) |
| P0.2 | Branches aufräumen | alle gemergten Branches lokal und auf GitHub gelöscht | erledigt (21.12.) |
| P0.3 | PC aufräumen | Build-Reste in `C:\cerebro-out` gelöscht; `C:\dev\cerebro-design`, Repo-ZIP und Produktfilm (Rev H) vom Desktop nach `C:\dev\archiv\` (Übersicht in `LIESMICH.txt` dort) | erledigt (21.12.) |
| P0.4 | Alte ESP-IDF-Installation `C:\.embuild` (5,9 GB, seit 12.12. ungenutzt) löschen | Traum löscht selbst (Sicherheitssperre für Löschungen außerhalb des Projekts) | wartet auf Traum |
| P0.5 | Diese Roadmap | `docs/roadmap.md` | erledigt (21.12.) |

## Phase H: Hardware

Ziel: eine bestückte Zusatzplatine, die auf das S/W-Board gesteckt wird, und eine Dock-Platine, beide am Board geprüft.

| Kennung | Aufgabe | Ergebnis | Abhängig von | Status |
|---|---|---|---|---|
| H1 | **Konzept Rev J**: Bauraum aus dem STEP des S/W-Boards, Lage im Querformat, Schichtaufbau, Akkugröße, Lage aller Bedienelemente nach Ergonomie, Blockschaltbild, Pinplan, Stückliste mit Bezugsquellen, Dock-Konzept (Pogo, Magnete, Tischanzeige) | `hardware/rev-j/README.md` und CadQuery-Bauraumstudie `hardware/rev-j/cad/bauraum.py` | – | erledigt (21.12.) |
| H1b | **Konzept Rev K** mit GDEY029T94: Anschlussvergleich, Varianten, Bedienung, Pinplan, Dock, Stückliste | `hardware/rev-k/README.md`, `hardware/rev-k/cad/bauraum.py` | – | erledigt (22.12.), Messliste offen |
| H2 | **S/W-Board in Betrieb nehmen und vermessen**: Panel-Aufdruck und Controller lesen (nur lesende Befehle), Treiber `cerebro_epd::bw` am Panel, Messreihe wie `display-messung.md`; J1 (Pin 1, Raster, Lage), Pads PWR, BOOT, VBUS, Akkustecker J6, Panelhöhe | Prüfprotokoll `docs/software/pruefprotokolle/bw-board.md`, Maße in `hardware/basis-board/README.md` | Lieferung | wartet (bestellt) |
| H3 | **Schaltplan Zusatzplatine** (KiCad) nach H1: Tasten REC, HOCH, RUNTER, Ein/Aus-Schieber, DRV2605L mit LRA, Status-LED an GPIO44, VBUS-Teiler an GPIO43, Ladekontakte mit Schottky und TVS, Testpunkte; keine Pins 7/9, keine I²C-Pull-ups | KiCad-Projekt `hardware/rev-j/zusatzplatine/`, ERC ohne Fehler | H1, KiCad | wartet auf KiCad-Installation |
| H4 | **Layout Zusatzplatine**: vorher Variante P oder D festlegen; Umriss aus H1, Tasten an den Platinenkanten, Bauteile nur dort, wo Bauraum ist, keine Kupferflächen vor der Antenne | DRC ohne Fehler, Gerber, Stückliste und Bestückungsliste für JLCPCB, 3D-Ansicht als STEP für das Gehäuse | H3 | offen |
| H5 | **Dock-Platine**: USB-C (nur Strom, 5,1 kΩ an CC), Schutzschalter TPS25200 (0,5 A, Überspannung), TVS, Gegenstück der Ladekontakte, Lage der Magnete | KiCad-Projekt `hardware/rev-j/dock/`, DRC, Gerber | H1 | offen |
| H6 | **Bestellung** Platinen, Teile und Muster (Zelle 602535, Magnetverbinder, Taster TL6340 über DigiKey) | Bestellnummern, Kosten | H4, H5 | braucht OK (Kosten) |
| H7 | **Inbetriebnahme Zusatzplatine**: Durchgang und Kurzschluss vor dem ersten Einschalten, alle Tasten, Schieber, LED, Haptik, Laden über Pogo und USB-C, Ruhestrom | Prüfprotokoll mit Log-Auszug | H6, S2 | offen |
| H8 | **Akku und Laufzeit**: Ladestrom passend zum Akku (R35 auf dem Board: 820 kΩ = 0,2 A, 360 kΩ = 0,5 A), Laufzeitmessung mit Aufnahmen und Ruhezustand | Messprotokoll, Laufzeit in README | H7, S6 | offen |

## Phase S: Software

Firmware, Web-Oberfläche, PC-Host und Apps. Die Firmware muss weiter auf dem Board **ohne** Zusatzplatine laufen (Spezifikation Abschnitt 4).

### Firmware

| Kennung | Aufgabe | Ergebnis | Abhängig von | Status |
|---|---|---|---|---|
| S1 | **GDEY029T94 als Standard** (Rev K), danach G-Panel-Treiber, `display_messung.rs`, Waveform-Sicherung und G-Doku entfernen | neues Panel läuft am Board nach `docs/software/display-gdey029t94.md`; `cerebro-epd` nur noch SSD1680 | Panel (23.12.) | Panel läuft am Board (24.12.); offen: alten Treiber und G-Doku entfernen |
| S2 | **Hochformat und neue Tastenlage** (Rev K): Oberfläche 128 × 296, Drehung 0 und 180 Grad, Tastenhinweise auf Höhe der Tasten, Erkennung der Zusatzplatine über I²C | Tests in `cerebro-core`, Vorschau in `docs/software/ui/` | H1b | fertig (22.12.), am Board offen |
| S3 | **Haptik und LED der Zusatzplatine**: Treiber für den in H1 gewählten Motortreiber, LED-Pin nach H1 (behebt Issue #7, Flackern beim Reset) | Prüfprotokoll | H7 | offen |
| S4 | **Fragen und Briefings** (bisher Nr. 5): Frage per RUNTER halten, Antwort als Text auf dem Display; Tages- und Wochenbriefing auf Knopfdruck, optional feste Uhrzeit | Prüfprotokoll gegen Nachbau der API | – | offen |
| S5 | **Abhaken am Gerät** (aus Nr. 4 und 6): REC lang in der Aufgabenliste, schreibt `erledigt.txt` | Tests, Prüfprotokoll | S2 | Code fertig (23.12.2026), am Board offen |
| S6 | **F8 Ruhezustand**: Deep-Sleep, Wecken über Tasten, Schieber und RTC; GPIO42/46 und alle Pins der Zusatzplatine im Schlaf festlegen; Dock erkennen (VBUS) und als Tischanzeige laufen | Ruhestrom gemessen und dokumentiert | H7 | offen |
| S7 | **Sprachen** (bisher Nr. 7): Deutsch und Englisch, Tabelle erweiterbar, Datums- und Zeitformat; Spracheinstellung auch für die Transkription (`languages`) | Snapshot-Tests je Sprache | – | offen |
| S8 | **F9 Update per WLAN**: neue Firmware aus dem GitHub-Release, Prüfsumme, Rückfall auf die alte Partition | Prüfprotokoll Update und Rückfall | – | offen |
| S9 | **Schlüssel schützen** (eigener Punkt): NVS-Verschlüsselung prüfen, damit der OpenAI-Schlüssel nicht im Klartext im Flash liegt; Folgen für Web-Flasher und Entwicklung bewerten | Entscheidungsvorlage, dann Umsetzung | – | offen |
| S10 | **Echter OpenAI-Aufruf** mit Traums Schlüssel: Transkription und Einordnung einmal echt prüfen | Prüfprotokoll | – | braucht OK (Kosten, Schlüssel) |
| S11 | **Opus statt WAV** (Spezifikation 6): nach Strommessung entscheiden | Messung, Entscheidung | S6 | offen |
| S16 | **Gesamtprüfung der Software** (23.12.2026): Befunde aus drei Durchsichten beheben (Abhaken der falschen Aufgabe, wirkungsloser Sync, Marker und Pausen bei Kartenstau, Schreiben beim Ausschalten) | Tests, Prüfprotokoll | – | Code fertig (23.12.2026), am Board offen |
| S17 | **Rest der Gesamtprüfung**: Ablaufdatum der Zertifikate prüfen (`CONFIG_MBEDTLS_HAVE_TIME_DATE`), gesperrte Aufnahmen am Gerät und im Web anzeigen, Sommerzeit der Uhr, Rückfrage beim Wechsel des Displaytyps, IP-Adresse auf der Info-Seite, Partitionspfad in `sdkconfig.defaults` unabhängig vom Ordner | Prüfprotokoll | – | offen |

### Web-Oberfläche am Gerät

| Kennung | Aufgabe | Ergebnis | Status |
|---|---|---|---|
| S12 | Englische Texte, Empfangsbestätigung und Löschen des Tons (für die App), Barrierefreiheit nach WCAG AA (Kontrast, Tastatur, Beschriftungen) | Prüfprotokoll im Browser | offen |
| S13 | Plugins in der Web-Ansicht anlegen und bearbeiten (bisher nur über den Host) | Prüfprotokoll | offen |

### PC-Host (optional)

| Kennung | Aufgabe | Ergebnis | Status |
|---|---|---|---|
| S14 | **Host umbauen** (bisher Nr. 6c): Gerät lädt Transkripte, Aufgaben und Termine mit hoch; KI-Teile H2 bis H5 zurückbauen (`/v1/audio/speech` endet am 06.01.2027); Langzeitarchiv, Sicherung der Karte, Web-Oberfläche wie am Gerät | Tests grün, weniger Code | offen |

### Apps (Android und iOS)

Flutter (Entscheidung 19.12.2026), ein Code für beide Systeme. Synchronisation über dieselbe Schnittstelle wie die Web-Ansicht.

| Kennung | Aufgabe | Ergebnis | Status |
|---|---|---|---|
| A1 | **Grundgerüst**: Kopplung mit PIN, Aufgaben, Termine, Transkripte holen, offline speichern und anzeigen | `software/app/`, Widget-Tests, Debug-APK | offen |
| A2 | **Ton-Übertragung** mit Empfangsbestätigung und einstellbarer Löschfrist (Voreinstellung 7 Tage) | Prüfprotokoll Gerät und Handy | offen |
| A3 | **Lokale Benachrichtigungen** (ohne Firebase, Entscheidung 20.12.2026) für Termine und Aufgaben | Prüfprotokoll | offen |
| A4 | **iOS**: Bauen braucht macOS mit Xcode (auf dem Windows-PC nicht möglich, Weg: GitHub-Actions-Runner mit macOS); Verteilung braucht ein Apple-Entwicklerkonto | Build im CI | braucht OK (Apple-Konto 99 USD/Jahr; CI-Änderung) |
| A5 | **Signierte Releases** der Android-App | APK im Release | braucht OK (Signaturschlüssel, Entscheidung 20.12.2026) |

## Phase G: Gehäuse

| Kennung | Aufgabe | Ergebnis | Abhängig von | Status |
|---|---|---|---|---|
| G1 | **CAD Rev J** als ein eigenständiges CadQuery-Skript (keine Kette über alte Revisionen): Querformat, Sichtfenster mit Scheibe, Stößel für die Tasten der Zusatzplatine, Schieber, Lichtleiter, Lautsprecher- und Mikrofonöffnungen, Dichtung, Befestigung, Öse | `hardware/rev-j/cad/`, STEP und STL | H4 (STEP der Zusatzplatine) | offen |
| G2 | **Prüfskript**: Kollision aller Teile, Abstand zur Antenne, Tastenhub, Mindestwandstärken | Prüfbericht ohne Befund | G1 | offen |
| G3 | **Dock Rev J**: steht quer wie ein Bilderrahmen (Tischanzeige), Magnete richten aus, Federkontakte aus H5 | STEP, STL | G1, H5 | offen |
| G4 | **Zeichnungssatz und Bilder**: Fertigungszeichnungen, Explosionsansicht, Renderings für README und Website | PDF, PNG | G1 bis G3 | offen |
| G5 | **Passprobe** im 3D-Druck (SLS PA12 für das Gehäuse, FDM für das Dock) | Prüfprotokoll mit Fotos | G2 | braucht OK (Druckkosten) |
| G6 | **Bauanleitung Rev J**: Zusatzplatine aufstecken, zwei Litzen, Akku (Stecker umkrimpen, Polarität messen), Montage, Dock, Inbetriebnahme | interaktive Anleitung wie Rev H | G5, H7 | offen |
| G7 | Optional: Aluminium-Gehäuse mit Antennenfenster | Angebot | G5 | später |

## Phase W: Website

Produktseite für das fertige Gerät. Stack nach den Studioregeln: Astro auf Cloudflare Workers (Static Assets); Alternative ist GitHub Pages, wo heute der Web-Flasher liegt.

| Kennung | Aufgabe | Ergebnis | Status |
|---|---|---|---|
| W1 | **Konzept und Inhalte**: Was Cerebro ist, Funktionen, selbst bauen, installieren (Web-Flasher), App, Datenschutz, FAQ; Zielgruppen Nachbauer und Interessierte | Seitenplan, Texte | offen |
| W2 | **Umsetzung** mit Astro, eigene lizenzierte Schriften, Motion mit GSAP (maskierte Reveals), `prefers-reduced-motion`, WCAG AA, kein generischer KI-Look | Repo-Ordner `website/`, Build grün, Lighthouse-Bericht | offen |
| W3 | **Impressum und Datenschutzerklärung** (Pflicht in Deutschland), Analytics nur cookielos | Seiten online | offen |
| W4 | **Bilder und Film**: Renderings aus G4; der Produktfilm vom 13. bis 17.12. zeigt Rev H und wird neu gemacht (Brief und Zeitplan in `C:\dev\archiv\Cerebro_Produktfilm`) | Bilder, Film | offen |
| W5 | **Web-Flasher** in die Website einbinden, Release-Weg unverändert | Flash-Test im Browser | offen |
| W6 | **Domain und Hosting** | Seite unter eigener Adresse | braucht OK (Domainkosten, Konto) |

## Phase R: Release 1.0

| Kennung | Aufgabe | Status |
|---|---|---|
| R1 | Firmware 1.0, Hardware Rev J, App 1.0 gemeinsam veröffentlichen, mit Prüfprotokollen | offen |
| R2 | Rechtliches festhalten: Lizenz CC BY-NC (kein Verkauf). Für einen späteren Verkauf wären CE (Funkanlagenrichtlinie), WEEE, Batteriegesetz und Produktsicherheit nötig; bis dahin nur als Hinweis | offen |

---

## Eigene Punkte, die im Auftrag nicht standen

- **Issue #7** (LED flackert bei jedem Reset, weil das ROM-Bootlog auf GPIO43 läuft): entschieden in H1, LED auf GPIO44, Haptik über I²C; Umsetzung S3.
- **Akkusicherheit**: Der Lader ETA6098 hat keinen Temperaturfühler. Nur Zellen mit Schutzschaltung; die Firmware kann beim Laden die Innentemperatur (SHTC3) überwachen und warnen.
- **Ladestrom**: 0,2 A laden die 600-mAh-Zelle in rund 3,5 h; R35 zu tauschen lohnt erst bei Variante D (H8).
- **Schlüsselschutz** (S9) und **Update per WLAN** (S8) gehören vor ein öffentliches 1.0.
- **CI für Rust**: erledigt (21.12.). `.github/workflows/rust.yml` prüft bei jedem PR, der `software/` ändert, und auf main: `cargo fmt`, `clippy -D warnings` und `test` für den Workspace, dazu das Format der Firmware.
- **Fristen von OpenAI**: 06.01.2027 Ende von `/v1/audio/speech` (Sprachausgabe bleibt zurückgestellt), 14.01.2027 Ende von gpt-4o-mini (Standard im PC-Host), 26.02.2027 Ende von whisper-1 und gpt-4o-(mini-)transcribe (die Firmware nutzt schon `gpt-transcribe`).
- **Dock als Tischanzeige**: Steht das Gerät im Dock, darf die Anzeige häufiger auffrischen (Strom aus USB) und zeigt Tagesübersicht und Termine.

## Von Traum zu prüfen oder zu entscheiden

- **Board per USB anschließen**: S2 (PR #57) wartet auf den Log-Auszug vom Board, dann Merge.
- **Variante P oder D** (`hardware/rev-j/README.md`, Abschnitt 3): gewählt ist P (600 mAh, 20,1 mm); D bringt 800 bis 1000 mAh bei 26,9 bis 28,4 mm. Entscheidung vor H4.
- Hörprobe der Töne und der Wiedergabe (`docs/software/pruefprotokolle/audio-pruefprotokoll.md`).
- E-Paper zeigt den Einrichtungs-Bildschirm; Handy tritt dem Einrichtungs-WLAN bei, Schlüssel eingeben.
- Flashen im Browser (Web-Flasher).
- `C:\.embuild` löschen (P0.4).
- KiCad installieren (für H3 bis H5), siehe Antwort vom 21.12.2026.
- OK für Ausgaben: Platinen (H6), Passprobe (G5), echter OpenAI-Test (S10), Apple-Konto (A4), Domain (W6).

## Erledigt vor dieser Roadmap

F0 bis F4, F5 (Upload zum PC), F7 (Plugins), F8 teilweise (Herunterfahren, Akkuwächter), Host H1 bis H6, Audio mit ES8311 (#39), Einrichtungsseite (#43), OpenAI am Gerät (#45), Startbildschirm mit Aufgaben (#50), Design Entwurf 1 (#49), SNTP (#48), Web-Ansicht am Gerät (#52), Release v0.2.0, Web-Flasher (#40). Nachweise in `docs/software/pruefprotokolle/`.
