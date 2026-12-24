# Cerebro: Software-Spezifikation

Stand 21.12.2026 · Version 0.2 · Grundlage für die Umsetzung mit Claude Code. Reihenfolge und Stand der Arbeiten: `docs/roadmap.md`.

Markierungen: **Entschieden** gibt eine Festlegung von Traum wieder. **Vorschlag** ist eine Einschätzung und gilt als Arbeitsannahme, bis Traum sie bestätigt oder ändert. Offene Punkte stehen in Abschnitt 11.

## 1. Ziel

Cerebro nimmt Gedanken per Tastendruck auf und speichert sie offline auf der microSD-Karte. Im WLAN schickt das Gerät jede Aufnahme selbst mit dem OpenAI-Schlüssel des Nutzers zur Transkription und Einordnung (Aufgabe, Termin, Notiz), beantwortet Fragen zu alten Aufnahmen und erstellt Briefings. Das E-Paper zeigt Ruhe-Inhalte (Aufgaben, nächster Termin, Briefing), die Web-Ansicht auf dem Gerät und die App zeigen alles. Ein PC-Host ist optional und dient als Sicherung und Archiv (Entscheidungen 18. und 20.12.2026, Abschnitt 11).

Vorbild für den Funktionsumfang ist Pala Note 2.0 (Funktionsübersicht vom 08.12.2026). Dazu kommen Plugins und ein einfaches Gerätemenü.

## 2. Funktionsumfang

### 2.1 Übernommen von Pala Note (Entschieden)

| Funktion | Wo | Stand 21.12.2026 |
|---|---|---|
| Aufnahme per Taste, auch ohne WLAN | Gerät: Audio 16 kHz mono auf microSD | fertig (F3) |
| Zeitstempel-Marker während der Aufnahme | Gerät: Marker in den Metadaten | fertig (F3) |
| Lange Aufnahmen | Gerät: fortlaufend auf SD, kein Zeitlimit außer Speicher | fertig (F3) |
| WLAN, bis zu 5 Netze | Gerät: Netze in NVS; zuletzt genutztes zuerst, dann nach Signalstärke, nicht gefundene zuletzt (22.12.2026) | fertig (F5, Einrichtungsseite) |
| Transkription | Gerät über OpenAI (`gpt-transcribe`) | fertig, echter Aufruf ungeprüft |
| Automatische Einordnung: Aufgabe, Termin, Erinnerung | Gerät über OpenAI (`gpt-6-luna`) | fertig, echter Aufruf ungeprüft |
| Manuelle Tags (Pala Classic) | Gerät: Plugins, siehe 2.2 | fertig (F7) |
| Frage an frühere Aufnahmen | Gerät: Frage aufnehmen, Antwort als Text auf dem Display (Sprachausgabe später) | offen |
| Tages- und Wochenbriefing | Gerät: auf Knopfdruck, optional feste Uhrzeit, Kurzfassung auf dem E-Paper | offen |
| Web-Ansicht: Suche, Audio anhören und herunterladen, Aufgaben, Kalender | Gerät, auf Abruf mit PIN | fertig (Nr. 6) |
| Sicherung und Archiv | PC-Host (optional) | Empfang fertig (H1), Ausbau offen |

Die Spalte „Stand“ wird mit der Roadmap gepflegt.

### 2.2 Erweiterung: Plugins und Gerätemenü (Entschieden, Ausgestaltung Vorschlag)

Wunsch von Traum: Über die Web-Anbindung lassen sich später neue Arten des Festhaltens als Plugins hinzufügen; am Gerät wählt ein einfaches Menü sie aus.

Auslegung (Vorschlag, bitte bestätigen): Ein Plugin ist eine Aufnahmeart mit eigener Auswertung, zum Beispiel „Einkaufsliste“, „Trainingslog“, „Tagebuch“ oder „Idee für Projekt X“. Das Gerät kennt nur Name, Ansage und Grenzen des Plugins. Was mit dem Transkript passiert (Anweisung an die KI, Ausgabeformat, Ziel wie Aufgabenliste, Markdown-Datei oder Webhook), liegt allein auf dem Host.

Folgen:
- Neue Plugins brauchen kein Firmware-Update. Der Host liefert beim Sync ein Manifest, das Gerät baut daraus das Menü.
- Die automatische Einordnung aus 2.1 ist das Standard-Plugin „Auto“.
- Manuelle Tags sind Plugins mit fester Kategorie.
- Systemeinträge im Menü (Aufgaben, Synchronisieren, WLAN-Einrichtung, Einstellungen, Info) sind fest in der Firmware. Akkustand steht in der Kopfzeile, Anzeige drehen in den Einstellungen.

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

### 2.3 Grafische Oberfläche (Entschieden 11.12.2026, Display seit 21.12.2026 GDEY029T94)

Das Display ist das Good Display GDEY029T94: 2,9 Zoll, 128 × 296 Pixel **hochkant**, Schwarz/Weiß, SSD1680. Am Panel gemessen: 1,9 s je Voll-Refresh und 0,6 s je Teil-Refresh, mit Ein- und Ausschalten (`docs/software/pruefprotokolle/panel-gdey029t94.md`). Die Regeln unten stammen vom langsamen Farbpanel (Entscheidung Traum, `archiv/software/auftrag-display.md`) und gelten weiter.

- **Nur Schwarz und Weiß.** Kein Dithering, keine Grauflächen; Hervorhebung nur durch Invertieren und Linien.
- **Refresh-Regeln.** Während aktiver Bedienung (Menü oder Unterseite offen, oder letzte Taste vor weniger als 30 s) dürfen Refreshs direkt aufeinander folgen, jeweils erst nach BUSY frei und Panel-Sleep. Schließt ein Bildschirm, der während der Bedienung geöffnet wurde, von selbst (Menü-Timeout, Meldung), gilt das als Teil der Bedienung: Der Start-Bildschirm folgt sofort, statt bis zu 180 s das alte Bild stehen zu lassen. Meldungen aus dem Hintergrund (etwa ein Sync-Fehler ohne Tastendruck) zählen nicht als Bedienung. Im Ruhezustand höchstens ein Refresh je 180 s und mindestens einer in 24 h. Jeder Refresh wird in NVS mitgezählt.
- **Nur das neueste Bild.** Ein eigener Anzeige-Task zeichnet nach jedem Refresh den aktuellen Zustand. Zwischenstände werden verworfen, es gibt keine Warteschlange von Bildern. Tasten werden sofort verarbeitet, auch während ein Refresh läuft.
- **Sofortige Rückmeldung** auf jeden Tastendruck, weil das Bild nachläuft: Klick-Ton oder 20 ms Vibration (3.3).
- **Wenige Bildwechsel.** Jeder Bildschirm zeigt viel auf einmal. Menü mit 8 Einträgen je Seite, Aufgaben mit 4 zu je bis zu drei Zeilen, Auswahl als invertierte Zeile, Blättern über das Seitenende wechselt die Seite.
- **Tastenhinweise** stehen am rechten Rand neben den Tasten, in den Zeilen 7, 64 und 175. Am gezeichneten Gehäuse (Stand 23.12.2026) liegen die Tasten 18,5, 31,8 und 55,9 mm unter der Geräteoberkante, die sichtbare Fläche beginnt bei 17,7 mm; ihre Mitten sind also die Zeilen 4, 62 und 169. Der Versatz ist höchstens 1,4 mm, alle Hinweise liegen innerhalb der 10 und 15 mm langen Kappen (Konstanten `KEY_UP_Y`, `KEY_DOWN_Y`, `KEY_REC_Y` in `render.rs`).
- **Rahmen** auf jedem Bildschirm: oben links der Akku, unten WLAN (Kreuz ohne Verbindung), Zahl wartender Aufnahmen und „Stand HH:MM“ statt laufender Uhr. Stand ist die Uhrzeit des letzten Refreshs mit geändertem Inhalt; sie ändert sich nicht allein durch Zeitablauf (kein Refresh nur wegen der Uhr). Die Uhr (PCF85063) braucht Control_1 ohne EXT_TEST und STOP. Bis zum Host-Sync (F5) wird sie auf den Bauzeitpunkt gestellt.
- **Ansagen** beim Blättern (WAV vom Host) bleiben als Einstellung, Standard aus.
- **Drehung um 180°** als Einstellung; gedreht wird beim Zeichnen in den Puffer. 90° und 270° gibt es nicht. Sie gleicht ein kopfstehend eingebautes Panel aus; bei gedreht gehaltenem Gerät passen die Tastenhinweise nicht mehr zu den Tasten.
- **Anzeige-Trait mit Fähigkeiten** (Dauer eines Refreshs, Teil-Refresh ja oder nein). Am GDEY029T94 ist jede Änderung ein Teil-Refresh, nach 5 in Folge kommt ein voller, ebenso nach dem Start und nach einem Fehler. Das alte Farbpanel GDEM0154F61H (SSD2681) ist bis zum Umbau per Einstellung wählbar, erkannt wird es nicht. Es zeigt nur den oberen Teil der Oberfläche. Der erste Refresh ist dort voll, danach folgen bis zu 5 schnelle (12,3 s, nur bei 15 bis 35 °C), dann wieder ein Voll-Refresh (Messung `docs/software/pruefprotokolle/display-messung.md`, Entscheidung Traum 17.12.2026). Das Teilfenster PTLW spart keine Zeit.

Bildschirme (Vorschlag, Vorschau in `docs/software/ui/`):

| Bildschirm | Inhalt |
|---|---|
| Start | Wochentag und Datum, nächste Aufgabe oder nächster Termin, Kurzfassung des Tagesbriefings |
| Menü | Plugins aus dem Manifest (Standard-Plugin mit Stern markiert), danach Aufgaben, Synchronisieren, WLAN einrichten, Einstellungen, Info |
| Aufnahme | einmal beim Start gezeichnet: REC oder PAUSE, Plugin, Startzeit, Tastenbelegung; kein laufender Zähler |
| Meldung | Gespeichert, Fehler, Synchronisierung oder WLAN-Einrichtung; nach 30 s oder bei jeder Taste zurück zum Start |
| Aufgaben | Liste vom Host mit Fälligkeit |
| Einstellungen | Drehung, Einschalter Taster/Schieber, Ansagen an/aus, Display-Controller, Zurück |
| Info | Firmware-Version, freier Speicher, IP-Adresse, Host-Adresse |

Gestaltung seit 20.12.2026: Entwurf 1 „Etikett auf Perforation“ (nur Schwarz-Weiß, Perforationslinien oben und unten, Etiketten für Gruppen, Tastensymbole). Seit 22.12.2026 neu aufgeteilt für 128 × 296 hochkant; die Maße stehen in `docs/design/oberflaeche/MASSBLATT.md`, umgesetzt in `render.rs`. Die Soll-Bilder in `soll/` zeigen noch den Entwurf für 200 × 200 und gelten nur für den Stil. Schriften: Bitmap-Atlanten aus `software/cerebro-core/fonts/`, erzeugt von `software/tools/schriften/bdf_zu_monofont.py`; feste Texte (derzeit nur Deutsch) in `ui/strings.rs`.

Zustand und Zeichnen liegen in `cerebro-core` (Modul `ui`), ohne Hardwarezugriff. Das Werkzeug `software/tools/ui-vorschau` rendert alle Bildschirme mit Beispieldaten als PNG. Ob ein Refresh während einer Aufnahme im Mikrofon hörbar ist (Aufnahme-Bildschirm beim Start, Wechsel auf PAUSE), wird am Board geprüft, sobald die Aufnahme läuft (F3; Auftrag Display, Teil 2, Bildschirm Aufnahme).

## 3. Bedienung

### 3.1 Bedienelemente

Belegung und Lage nach Rev K, Variante C (Gerät hochkant, USB-C oben, Zusatzplatine; `hardware/rev-k/README.md`). Die alte Freiverdrahtung (Rev H: LED an GPIO43, Motor-MOSFET an GPIO44) ist archiviert und wird nicht mehr unterstützt.

| Element | GPIO | Lage |
|---|---|---|
| HOCH | GPIO1 | rechte Kante, 18 mm unter der Oberkante |
| RUNTER | GPIO2 | rechte Kante, 32 mm |
| REC | GPIO3 | rechte Kante, 56 mm, groß, gerillt |
| Status-LED | GPIO44, aktiv LOW | rechte Kante, unter REC |
| Ein/Aus-Schieber | GPIO18 über Key2 Pin 2 (Litze) | Oberkante, rastend |
| Haptik | DRV2605L an I²C (0x5A) mit LRA | innen |
| VBUS-Erkennung | GPIO43 über Teiler | innen |
| PWR, BOOT | GPIO18, GPIO0 | Nadellöcher in der linken Kante |
| Ladekontakte | – | Unterkante |

### 3.2 Gesten (Vorschlag)

Erkennung: kurz unter 400 ms, lang ab 600 ms gehalten, doppelt bei zwei kurzen Drücken innerhalb von 350 ms. Entprellung 30 ms. Alle Zeiten sind Konstanten in `cerebro-core`.

Umsetzung (F1, `cerebro_core::ui::gestures`):
- „Lang“ wird schon beim Halten gemeldet (nach 600 ms), nicht erst beim Loslassen; das Loslassen danach kommt als eigenes Ereignis (`LongReleased`, für Push-to-talk in F6).
- Ein Druck zwischen 400 und 600 ms ergibt keine Geste.
- „Doppelt“ gibt es nur bei HOCH. Dort kommt „kurz“ erst nach Ablauf des Fensters von 350 ms; bei REC und RUNTER sofort beim Loslassen.
- BOOT (GPIO0) zählt als REC. Auf dem unmodifizierten Board ist PWR (GPIO18, fest verlötet) im Modus `taster` zugleich RUNTER (kurz: Menü und Blättern; lang ab 600 ms: Status ansagen; 2 s halten: ausschalten, F8). Wer PWR beim Einschalten hält, löst damit nichts aus; PWR zählt erst nach dem ersten Loslassen. HOCH gibt es nur per Konsole, im Menü genügt RUNTER wegen des Umlaufs. BOOT lang dreht nicht mehr (F4); die Drehung steht in den Einstellungen.
- Konsole: `hoch`, `runter`, `rec`, jeweils mit `kurz`, `lang` oder `doppelt`; dazu `bild` (zeigt das Bild `/sdcard/bild.pbm` im Wechsel mit der Oberfläche).
- Einschaltlogik: `cerebro_core::power`, Herunterfahren in `energie.rs`. Mit Zusatzplatine gilt der Schieber von Anfang an: Steht er beim Start auf AUS (etwa weil das Dock ein ausgeschaltetes Gerät versorgt), schaltet das Gerät gleich wieder ab. **Zum Flashen also auf EIN stellen.**
- Eine Aufgabe lässt sich nur abhaken, wenn das Display die aktuelle Liste schon zeigt; sonst kommt die Fehler-Rückmeldung.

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
| HOCH kurz | Marker setzen; das Display zeigt die Zahl der Marker. In der Pause ohne Wirkung |
| RUNTER kurz | Pause und Fortsetzen |

**Menü**

| Geste | Wirkung |
|---|---|
| HOCH, RUNTER | blättern, mit Umlauf über das Listenende; Ansage nur, wenn eingeschaltet |
| REC kurz | auf einem Plugin: einmalig mit diesem Plugin aufnehmen, danach gilt wieder das Standard-Plugin; auf einem festen Eintrag: öffnen oder ausführen |
| REC lang | dieses Plugin als Standard setzen |
| 30 s ohne Eingabe | Menü schließen (gilt auch für Aufgaben, Einstellungen und Info) |

**Aufgaben, Einstellungen, Info**: HOCH und RUNTER blättern, REC kurz schaltet die Einstellung um oder führt zurück ins Menü. In der Aufgabenliste hakt REC lang die gewählte Aufgabe ab, sie verschwindet aus der Liste. Auf der Info-Seite führt jede Taste zurück.

**Wiedergabe (Antwort, Briefing, Ansage)**: jede Taste bricht ab.

### 3.3 Rückmeldung (Vorschlag)

| Ereignis | Vibration | LED | Ton |
|---|---|---|---|
| Aufnahme startet | 1 × 80 ms | an, solange aufgenommen wird | kurzer Ton |
| Marker | keine (Motor stört das Mikrofon); Zahl der Marker auf dem Display | bleibt an | keiner |
| Aufnahme gespeichert | 2 × 60 ms | aus | |
| Frage gesendet | 1 × 60 ms | blinkt bis zur Antwort | |
| Fehler (keine Karte, Karte voll, kein WLAN bei Frage) | 1 × 400 ms | 3 × schnell | Fehlerton |
| Akku unter 15 % | 3 × 60 ms beim Aufwachen | | |
| Jeder Tastendruck außerhalb einer Aufnahme | 20 ms | | oder Klick statt Vibration; Auswahl in F2 |

Rechtlicher Rahmen: Eine laufende Aufnahme muss erkennbar sein (§ 201 StGB). Die LED leuchtet deshalb während jeder Aufnahme, auch bei Fragen; das ist nicht abschaltbar. Das ist keine Rechtsberatung.

Motor und Mikrofon: Während einer Aufnahme vibriert der Motor nicht. Startpuls und Aufnahmebeginn liegen mindestens 150 ms auseinander.

## 4. Betrieb auf dem unmodifizierten Board

Anforderung von Traum: Die Software läuft schon jetzt auf dem Board ohne Zusatzelektronik. Mit angesteckter Zusatzplatine (Tasten, Motor, LED, Schieber) funktioniert alles ohne Codeänderung.

Lösung (Vorschlag):

1. **Alle Pins sind von Anfang an aktiv.** GPIO1, 2 und 3 laufen als Eingänge mit internem Pull-up. Ohne Taster bleiben sie HIGH, also „nicht gedrückt“. GPIO44 (Status-LED, aktiv LOW) ist Ausgang und geht direkt nach dem Reset, gleich nach GPIO17, auf HIGH (aus); der Pull-up bleibt an. GPIO43 (VBUS-Erkennung) ist Eingang ohne Pull-up und wird nie getrieben. Ohne Zusatzplatine hat beides keine Wirkung, der Pegel von GPIO43 wird dann nicht ausgewertet.
2. **BOOT-Taster (GPIO0) als Ersatz-REC.** Nach dem Start ist GPIO0 ein normaler Eingang. Die Firmware wertet ihn genauso aus wie REC. Die Zuordnung bleibt auch nach dem Umbau aktiv, schadet nicht und dient als Notbedienung.
3. **Virtuelle Tasten über die serielle Konsole.** Zeilen wie `hoch`, `runter`, `rec`, `rec lang`, `hoch doppelt` erzeugen dieselben Ereignisse wie echte Tasten. So lassen sich Menü und Briefings ohne HOCH und RUNTER testen.
4. **Einschaltlogik als Einstellung.** `einschalter = taster | schieber`, gespeichert in NVS, umschaltbar über die Konsole:
   - `taster` (unmodifiziertes Board): PWR ist ein Taster. Einschalten per PWR, Ausschalten durch PWR 2 s halten.
   - `schieber` (Rev K, Litze an Key2 Pin 2): Der Schieber hält PWR in Stellung EIN gedrückt. Meldet GPIO18 länger als 200 ms „losgelassen“, fährt die Firmware herunter und gibt GPIO17 frei.
   - Ohne gespeicherte Wahl gilt `taster`, mit erkannter Zusatzplatine `schieber` (Punkt 6).
5. **Konsole nur über USB-Serial-JTAG.** GPIO43 (VBUS-Erkennung) und GPIO44 (Status-LED) sind UART0. Die Konsole darf UART0 nicht benutzen.
6. **Zusatzplatine erkennen.** Bei jedem Start liest die Firmware das Statusregister des Haptik-Treibers DRV2605L (I²C 0x5A). Meldet er die Geräte-ID 7, steckt die Zusatzplatine: Vibration und VBUS-Erkennung sind an, und ohne gespeicherte Einschaltlogik gilt `schieber`. Antwortet niemand, läuft alles wie auf dem unmodifizierten Board, ohne LED und Motor. Eine gespeicherte Einschaltlogik geht immer vor.
7. **Vibration** (`cerebro_core::haptics`): DRV2605L in der Betriebsart RTP mit dem LRA Vybronics VLV041235L. Der Treiber schreibt nur bei einem Wechsel, bremst nach jedem Puls 100 ms und geht dann in den Standby. Während einer Aufnahme steht er im Standby; das erzwingt die unterste Schicht.

   | Register | Wert | Herkunft |
   |---|---|---|
   | 0x16 RATED_VOLTAGE | 0x46 | 1,8 Vrms bei 240 Hz (Vybronics S. 4), TI SLOS854D Gleichung 5 |
   | 0x17 OD_CLAMP | 0x7B | 2,61 V Spitze, höchstens 1,85 Vrms Sinus (Vybronics S. 4), TI Gleichung 9 |
   | 0x1A Feedback | 0xA8 + BEMF_GAIN | LRA, Bremsfaktor 2, Regelverstärkung 2 (TI 8.5.6) |
   | 0x1B Control1 | 0x90 | DRIVE_TIME 16 = 2,1 ms, halbe Periode bei 240 Hz (TI Tabelle 24) |
   | 0x18, 0x19 | aus der Kalibrierung | gespeichert in NVS |

   Die Auto-Kalibrierung läuft nur auf Befehl (`haptik kalibrieren` in der Konsole), einmal nach dem Einbau des Motors, nicht beim Start. Vorher gelten die Vorgabewerte des Chips. Register 0x1E schreibt die Firmware nie: Bit 0 brennt die Einstellungen unumkehrbar in den Chip.
8. **Weckimpuls des Docks** (`cerebro_core::dock`): Erscheint VBUS, zieht die Zusatzplatine GPIO2 für 0,12 bis 0,20 s auf LOW (gerechnet). Ein Druck auf RUNTER, der höchstens 30 ms vor oder 200 ms nach der Flanke von GPIO43 beginnt, gilt bis zum Loslassen als Weckimpuls und löst nichts aus.
9. **VBUS** steht im Log: jeder Wechsel und alle 10 s als `VBUS=HIGH` oder `LOW`, ohne Zusatzplatine `-`. Das ist die Grundlage für den Tischmodus (S6). Eine Ladeanzeige gibt es nicht, das Akkusymbol sieht keine vor.

Bekannte Einschränkungen, am Board geprüft in F0 (12.12.2026):
- GPIO3 teilt die Leitung mit der grünen Onboard-LED und ist ein Strapping-Pin. Gemessen: Mit internem Pull-up liest die Firmware beim Start (rund 3,6 s nach dem Reset) und im Betrieb sauber HIGH; den Strapping-Pegel im Moment des Resets belegt das nicht. Ob die LED beim Drücken leuchtet, lässt sich erst mit eingelötetem REC-Taster prüfen.
- PWR (GPIO18): gemessen gedrückt = LOW, losgelassen = HIGH. Beim Drücken und nach dem Loslassen gab es einzelne kurze Wechsel (130 bis 240 ms). Ob das Prellen ist oder kurzes Nachdrücken, ist offen; F1 prüft das bei der Entprellung, bevor die 200-ms-Schwelle der Einschaltlogik `schieber` gilt.
- Nach dem Abziehen von USB lief das Board im Akkubetrieb ohne Reset weiter (GPIO17 HIGH). Kaltstart aus dem Akkubetrieb (Akkustecker ab und an, PWR 2 s halten) bestanden: Das Board lief rund 2,5 Minuten im Akkubetrieb, bis USB dazukam, insgesamt mindestens 243 s ohne Reset. Mit USB-Versorgung bleibt es vermutlich auch bei GPIO17 LOW an; Ausschalten nur im Akkubetrieb testen.
- GPIO17 geht erst rund 0,56 s nach dem Reset auf HIGH (ROM, Bootloader, PSRAM-Test vor `main()`). Vermutlich muss PWR beim Einschalten mindestens so lange gedrückt bleiben; die Mindestdauer ist nicht gemessen, 2 s Halten hat funktioniert. Ein erster Versuch mit kurzem Tippen blieb vermutlich deshalb erfolglos (nicht sicher belegt). Ob der PSRAM-Test entfallen soll, um die Zeit zu verkürzen, entscheidet F8.
- GPIO43 gibt nach jedem Reset das Bootlog des ROM aus (UART0 TXD) und treibt dabei gegen den Teiler der Zusatzplatine; das hebt VBUS höchstens auf 0,30 V (gerechnet). Die Firmware schaltet den Pin als Erstes nach GPIO17 und GPIO44 auf Eingang. Die Status-LED an GPIO44 flackert dabei nicht mehr (Issue #7). Nach dem Wecken aus dem Deep-Sleep unterdrückt `esp_deep_sleep_disable_rom_logging()` das Bootlog; das gehört zu F8.
- GPIO44 (Status-LED, aktiv LOW) liegt nach jedem Reset bis zum Start der Firmware auf internem Pull-up (etwa 45 kΩ), dazu 100 kΩ auf der Zusatzplatine: Die LED bleibt aus. Beim Herunterfahren hält die Firmware den Pin HIGH.

## 5. Architektur

```
 Cerebro (ESP32-S3)                         OpenAI-API (Schlüssel des Nutzers)
 ──────────────────                         ──────────────────────────────────
 Tasten, Vibration, LED, Ton
 Audio 16 kHz mono auf microSD    ──WLAN──▶  /audio/transcriptions (gpt-transcribe)
 Einordnung, Aufgaben, Termine   ◀────────   /chat/completions (gpt-6-luna)
 E-Paper-Seiten, Menü, Plugins
 Web-Ansicht cerebro.local       ──────────▶ Browser, App (Flutter, Android und iOS)
 Kopie an den PC-Host (optional) ──────────▶ PC: Empfang, Archiv, Sicherung
```

Stand 21.12.2026. Bis 18.12.2026 lag die Auswertung auf dem PC (whisper.cpp, Claude-API oder Ollama, lokale TTS); das ist überholt.

### 5.1 Crates

| Crate | Aufgabe | Läuft auf |
|---|---|---|
| `cerebro-core` | Gestenerkennung, Zustandsautomat, Oberfläche (Bildschirme, Zeichnen mit `embedded-graphics` auf einen 1-Bit-Puffer, Refresh-Planung), Plugin-Manifest, Dateinamen, Metadaten, Rückmeldemuster; kein Hardwarezugriff; `no_std` mit `alloc` | Gerät und PC, `cargo test` |
| `cerebro-proto` | Typen und Serialisierung für Upload, Manifest, Status | Gerät und Host |
| `cerebro-fw` | Firmware auf `esp-idf-svc`: Treiber, Aufnahme, SD, WLAN, Sync, Energie, OTA | Gerät |
| `cerebro-epd` | Treiber für das Panel GDEY029T94 (SSD1680) und bis zum Umbau das alte Farbpanel (SSD2681) | Gerät |
| `cerebro-host` | Server, Pipeline, Web-Oberfläche, Plugin-Verwaltung | PC |
| `cerebro-ui-preview` (`software/tools/ui-vorschau`) | rendert die Bildschirme mit Beispieldaten als PNG nach `docs/software/ui/`; Snapshot-Tests | PC |

Ordner (Vorschlag): `software/` mit einem Cargo-Workspace für `cerebro-core`, `cerebro-proto`, `cerebro-host` und die Werkzeuge unter `software/tools/`. `software/firmware/` ist ein eigenes Cargo-Projekt mit eigener `rust-toolchain.toml` (Kanal `esp`) und `.cargo/config.toml`, das `cerebro-core` und `cerebro-proto` per Pfad einbindet. Grund: Die Firmware braucht das Ziel `xtensa-esp32s3-espidf` mit `build-std`, der Host nicht.

### 5.2 Hardware-Schicht der Firmware

Jede Peripherie steckt hinter einem Trait, die Anwendungslogik kennt nur die Traits:

| Trait | Implementierung |
|---|---|
| `Eingabe` | GPIO1, 2, 3, BOOT, PWR, serielle Konsole; liefert Rohereignisse an die Gestenerkennung in `cerebro-core` |
| `Haptik` | DRV2605L über I²C (0x5A) |
| `Statuslicht` | GPIO44, aktiv LOW |
| `Audio` | ES8311 über I²C und I²S; Aufnahme und Wiedergabe; GPIO42 versorgt den Audioteil (LOW = an), GPIO46 schaltet den Verstärker (HIGH = an) |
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
  "uhr_sicher": true,
  "dauer_ms": 48210,
  "art": "notiz",
  "plugin": "auto",
  "marker_ms": [12040, 30115],
  "pausen_ms": [[20000, 24500]],
  "sync": "wartet"
}
```

Zeiten (F3, `cerebro_core::recording`): Alle Zeiten zählen in Millisekunden ab Aufnahmebeginn auf der Wanduhr, Pausen eingerechnet; `dauer_ms` ist die Gesamtdauer. Das WAV enthält nur Ton ohne die Pausen, seine Länge ist `dauer_ms` minus die Summe der Pausen. `start` ist die Ortszeit mit dem Abstand zu UTC. Höchstens 256 Marker und 64 Pausen je Aufnahme. Die Kennung ist die Startzeit plus vier Hexziffern.

`uhr_sicher` (22.12.2026) ist `true`, wenn ein Zeitserver die Uhr gestellt hatte. `false` heißt, dass sie ab dem Bauzeitpunkt der Firmware lief oder nicht lesbar war; `start` und die Kennung sind dann nur geschätzt. Das Gerät merkt sich das im freien Byte der Uhr (PCF85063, Register 0x03), das seinen Inhalt zusammen mit der Zeit verliert. Nach dem Update auf diese Firmware gilt die Uhr bis zum ersten Zeitabgleich als unsicher. Fehlt das Feld (ältere Aufnahmen), gilt die Uhr als richtig.

Sichern und Wiederherstellen (22.12.2026): Kopf und Metadaten stehen schon beim Aufnahmebeginn auf der Karte, das JSON mit `dauer_ms` 0. Alle 5 s setzt das Gerät die Länge im WAV-Kopf und sichert die Datei (`sync_all`); nach einem Stromausfall fehlt höchstens diese Zeit plus der Ton im Puffer (bis rund 32 s bei einem Kartenstau). Marker, Pausen und Stopp gelten ab dem Tastendruck, auch wenn das Schreiben gerade wartet. Bricht eine Aufnahme durch einen Fehler ab, wird sie mit dem Ton bis dahin abgeschlossen. Beim Start stellt das Gerät Aufnahmen ohne gültiges JSON oder mit `dauer_ms` 0 aus der Dateigröße fertig (Plugin aus dem JSON, sonst `auto`; Marker und Pausen sind dann verloren), danach laufen Upload und KI wie gewohnt. Ein JSON mit `dauer_ms` 0 ohne Ton wird gelöscht. Ohne Codec (ES8311) lehnt das Gerät die Aufnahme mit einer Fehlermeldung ab; der Zähler statt Ton ist nur mit `test quelle zaehler` wählbar.

Platz auf der Karte (22.12.2026, Schwellen als Vorschlag ohne Messung): Eine Aufnahme beginnt nur ab 8 MB freiem Platz. Während der Aufnahme prüft das Gerät alle 5 s und beendet sie unter 4 MB ordentlich; sie ist dann gespeichert, das Display zeigt „Die microSD-Karte ist voll.“. Unter 1 MB sendet das Gerät nichts an OpenAI, weil das bezahlte Ergebnis nicht auf die Karte passen könnte. Ist der freie Platz nicht lesbar, wird aufgenommen und gewarnt.

`art` ist `notiz` oder `frage`. `sync` ist `wartet`, `gesendet` oder `bestaetigt`. Gelöscht wird nur nach `bestaetigt` und erst, wenn der Platz knapp wird.

WLAN-Zugangsdaten und das Host-Token liegen in NVS, nie auf der Karte und nie im Repository.

## 7. Schnittstelle Gerät und Host (Vorschlag)

Vorbild open-plaud. Alle Anfragen tragen `Authorization: Bearer <token>`; das Token entsteht bei der Kopplung im Einrichtungsportal.

| Anfrage | Zweck |
|---|---|
| `PUT /v1/recordings/<id>/meta` und `PUT /v1/recordings/<id>/audio` | Aufnahme hochladen: erst Metadaten-JSON, dann WAV (Content-Length Pflicht); Antwort `201`. Wiederholen überschreibt dieselbe Aufnahme. Ersetzt das frühere `POST /v1/recordings` (H1, 18.12.2026): zwei Anfragen lassen sich auf dem Gerät streamen und nach Abbruch einzeln wiederholen, ohne Multipart |
| `POST /v1/questions` | Frage hochladen; Antwort enthält die Antwort-WAV oder `202` mit Abfrage-URL |
| `GET /v1/manifest` | Manifest. Das Gerät schreibt und lädt es nur neu, wenn es sich geändert hat |
| `GET /v1/files/<pfad>` | einzelne Datei aus dem Eingang laden |
| `POST /v1/device/status` | Akku, freier Speicher, Firmware-Version |

Fehler beim Hochladen (22.12.2026): Ohne Verbindung, bei `401` und bei `5xx` endet der Durchlauf, der nächste folgt nach jeder Aufnahme, sonst nach 15 min. Lehnt der Host eine Aufnahme anders ab, fehlt ihr WAV oder bricht die Verbindung mitten im Senden ab, wartet nur diese Aufnahme (30 min, jedes Mal doppelt so lang, höchstens 24 h), die anderen gehen weiter hinaus. Sie bleibt auf `wartet`. Zwei solche Fehler in Folge beenden den Upload bis zum nächsten Durchlauf.

Host-Adresse zuerst fest eingestellt (IP des PCs im Heimnetz), später per mDNS `_cerebro._tcp`.

Alle Bildschirme der Oberfläche (2.3) zeichnet das Gerät selbst mit `embedded-graphics` aus den Daten vom Host (Manifest, Aufgaben, Briefing-Kurzfassung, nächster Termin). Fertige Bilder vom Host (128 × 296, 1 Bit je Pixel, 4736 Byte) bleiben als Option für Inhalte, die das Gerät nicht selbst zeichnen kann; das Gerät überträgt sie dann nur ins Panel.

## 8. Host auf dem PC (optional)

Seit 18.12.2026 optional, seit 20.12.2026 als Sicherung, Archiv und Quelle für die App auszubauen (Abschnitt 11). Die KI-Teile (H2 bis H5) bleiben nur, bis das Gerät die Transkripte hochlädt; danach werden sie zurückgebaut (Roadmap Phase S). Die folgenden Punkte beschreiben den ursprünglichen Entwurf:

- Server in Rust (axum), Datenbank SQLite mit Volltextsuche (FTS5), Ablage der Audiodateien im Dateisystem.
- Transkription über die OpenAI-API (Entscheidung Traum 18.12.2026); Sprache Deutsch, Englisch automatisch erkannt.
- KI-Backend: OpenAI-API für alle Funktionen (Entscheidung Traum 18.12.2026, Abrechnung nach Anfragen). Schlüssel nur als Umgebungsvariable `OPENAI_API_KEY` auf dem PC, nie im Repository oder auf dem Gerät. Die Schnittstelle bleibt austauschbar:
  - **OpenAI-API**: Transkription, Einordnung, Antworten, Briefings, Plugin-Auswertung, Sprachausgabe. Kostenlimit im OpenAI-Konto setzen.
  - **Ollama** (optional): lokal, ohne Kosten, ohne Cloud, für Tests ohne Schlüssel.
- Sprachausgabe über die OpenAI-API erzeugt Antworten, Briefings und Plugin-Ansagen; der Host wandelt sie in WAV, 16 kHz mono.
- Web-Oberfläche: Suche, Audio anhören und herunterladen, Aufgaben, Kalender, Plugins anlegen und bearbeiten.
- Briefings: Tagesbriefing täglich zu einer festen Uhrzeit, Wochenbriefing sonntags, beide auch auf Abruf.

Hinweis: Die README verspricht „Keine Cloud“. Mit der OpenAI-API verlassen Audio und Transkripte den PC. Die README muss das ehrlich angeben, bevor die OpenAI-Anbindung in Betrieb geht.

## 9. Energie (Vorschlag)

- GPIO17 sofort nach dem Start auf HIGH, im Deep-Sleep halten. LOW im Deep-Sleep erst nach der Messung am Board (Entscheidung Traum 22.12.2026).
- Ruhezustand: Deep-Sleep, Wecken per ext1 ANY_LOW auf GPIO1, 2, 3 und GPIO0; GPIO18 je nach Einschaltlogik; RTC-Interrupt (GPIO5) für Briefing-Zeit und Sync-Fenster.
- WLAN nur für den Sync an, danach aus. Sync bei Aufnahmeende, auf Abruf und stündlich, wenn Aufnahmen warten.
- Akkuspannung an GPIO4 über Teiler 200 kΩ / 200 kΩ, also Messwert mal 2.

## 10. Meilensteine (Reihenfolge laut Traum: Firmware zuerst)

Erledigt sind F0 bis F5, F7, F8 teilweise und H1 bis H6. Was offen ist, steht mit Reihenfolge in `docs/roadmap.md`; die Tabelle bleibt als Definition der Meilensteine.

Jeder Meilenstein ist ein eigener Branch und ein eigener Pull Request. Logik in `cerebro-core` bekommt Unit-Tests; Hardware-Teile bekommen ein Prüfprotokoll mit Log-Auszug vom Board.

| Nr. | Inhalt | Fertig, wenn |
|---|---|---|
| F0 | Toolchain auf Windows, Projektgerüst, Power-Hold GPIO17, Log über USB-Serial-JTAG, Pegel von GPIO0, 1, 2, 3, 18 und Akkuspannung im Log | Board startet im Akkubetrieb, bleibt an, Log zeigt alle Pegel |
| F1 | Gestenerkennung und Zustandsautomat in `cerebro-core`, Eingabe-Trait mit BOOT, GPIO1 bis 3 und Konsole, Einschaltlogik `taster`/`schieber` | Tests grün; Gesten über BOOT und Konsole erscheinen im Log |
| F2 | Haptik (GPIO44), Statuslicht (GPIO43), Töne über ES8311 und Verstärker | Rückmeldemuster aus 3.3 laufen; Ton hörbar |
| F3 | Aufnahme: ES8311-ADC, I²S 16 kHz mono, WAV auf SD, Metadaten, Marker, Pause, RTC-Zeit | 10 Minuten Aufnahme ohne Aussetzer auf der Karte, am PC abspielbar |
| F4 | E-Paper-Treiber G-Panel, Statusseite, Bild aus Datei, Refresh-Regeln aus 2.3, Drehung um 180° (vorgezogen im Auftrag Display, Teil 1) | Statusseite erscheint; Teil-Refresh getestet und Ergebnis dokumentiert |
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
| KI-Backend | **Entschieden 18.12.2026: OpenAI-API** für alle KI-Funktionen. **Geändert 18.12.2026: Das Gerät spricht selbst mit OpenAI** (wie Pala Note 2.0), ohne PC. Schlüssel kommt über die Einrichtungsseite des Geräts in das NVS, unverschlüsselt (Entscheidung Traum; Abhilfe Kostenlimit im OpenAI-Konto). Verarbeitung direkt nach jeder Aufnahme, ohne WLAN später nachgeholt |
| Display: G-Panel oder Schwarz/Weiß | **Entschieden 21.12.2026: Good Display GDEY029T94, 2,9 Zoll, 128 × 296, Schwarz/Weiß, hochkant, am vorhandenen 1.54G.** Ersetzt die Entscheidung vom 18.12.2026 für das S/W-Board von Waveshare (abbestellt). Treiber `cerebro_epd::bw` ist Standard und läuft am Panel (24.12.2026); Unterlagen und Checkliste in `docs/software/display-gdey029t94.md` |
| Host-Server (PC) | axum mit tokio (H1 bis H6). **Ab 18.12.2026 optional als Sicherung**: Ist ein PC eingerichtet, lädt das Gerät Aufnahmen zusätzlich dorthin; die KI-Teile des Hosts bleiben, werden aber nicht weiterentwickelt |
| ES8311-Treiber | **Geändert 18.12.2026: Init-Sequenz aus dem Waveshare-Beispiel** für dieses Board (Espressif-Treiber, Apache-2.0), Herkunft in Kommentar und `NOTICE.md`. Das öffentliche Datenblatt enthält keine Registertabelle |
| Aufnahmeformat | WAV, Opus nach Messung |
| Web-Oberfläche | **Entschieden 18.12.2026: auf dem Gerät, auf Abruf** über den Menüpunkt „Web-Ansicht“: WLAN und Webserver an, Adresse auf dem Display (`http://cerebro.local`), nach 10 min ohne Zugriff aus. Inhalt wie Pala Note: Suche, Anhören, Herunterladen, Aufgaben, Kalender |
| Sprachen | **Entschieden 18.12.2026: Deutsch, Englisch und weitere** über eine Übersetzungstabelle; Datums- und Zeitformat einstellbar |
| Installation | **Entschieden 18.12.2026: Web-Flasher** (ESP Web Tools, Apache-2.0) auf GitHub Pages, Die Firmware wird lokal gebaut und am Board geprüft (Prüfprotokoll), `software/firmware/release-dateien.sh` erzeugt Bootloader, Partitionstabelle und App; sie hängen am Release, die GitHub Action veröffentlicht daraus die Seite `web-flasher/` auf GitHub Pages. Geflasht werden nur diese drei Teile (0x0, 0x8000, 0x20000), NVS bleibt erhalten |
| Companion-App | **Entschieden 18.12.2026: eigene Android-App mit Synchronisation**: holt Transkripte, Aufgaben und Termine vom Gerät, speichert sie im Telefon, zeigt sie offline, mit Benachrichtigungen |
| Android-Technik | **Entschieden 19.12.2026: Flutter** (SDK liegt auf dem PC) statt der bisherigen Java-WebView-App |
| Modelle | **Entschieden 19.12.2026:** Transkription `gpt-transcribe`, Einordnung `gpt-6-luna`; Namen in der Konfiguration. Sprache der Erkennung folgt der am Gerät gewählten Oberfläche (einstellbar) |
| Antwort auf Fragen | **Entschieden 19.12.2026: Text auf dem Display (mit Ton), Sprachausgabe später.** OpenAI schaltet `/v1/audio/speech` am 06.01.2027 ab; der Nachfolger geht nur über die Realtime-API mit WebSocket. Sprachausgabe bleibt eingeplant, nach den Kernfunktionen |
| Einrichtungs-WLAN | **Entschieden 19.12.2026: WPA2**, Passwort steht zufällig auf dem Display; Einrichtungsseite mit Datenschutzhinweis (OpenAI, § 201 StGB bei Aufnahmen Dritter, Kostenlimit im OpenAI-Konto), der vor dem Speichern des Schlüssels bestätigt wird; derselbe Text in der README |
| Web-Zugriff | **Entschieden 19.12.2026: 6-stellige PIN vom Display** beim Öffnen der Web-Ansicht, gilt bis die Ansicht endet |
| Ton nach der Verarbeitung | **Entschieden 19.12.2026:** Die WAV-Datei wird nach einstellbarer Zeit automatisch aufs Android-Handy übertragen; wann sie auf der Karte gelöscht wird, ist einstellbar (sofort nach dem Text, nach Übertragung plus Frist, nie). Entwurf: Löschen nach Übertragung erst nach Empfangsbestätigung der App; „sofort nach dem Text“ löscht ohne Kopie und wird in den Einstellungen entsprechend benannt |
| Briefing | **Entschieden 19.12.2026: auf Knopfdruck**, dazu optional eine feste Uhrzeit (Standard aus; das Gerät wacht dafür auf und braucht WLAN) |
| Kosten | **Entschieden 19.12.2026:** Das Gerät zählt Aufnahmeminuten und geschätzte OpenAI-Kosten je Monat und zeigt sie auf der Einrichtungsseite an, ohne Abschalten |
| Sprachen | **Präzisiert 19.12.2026: zuerst nur Deutsch und Englisch**, Tabelle erweiterbar |
| Abhängigkeiten | **Freigabe 19.12.2026** für die Firmware: Crate `serde_json` und ESP-IDF-Komponente `mdns` (Nennung im PR und in `NOTICE.md`); alles weitere Neue wird einzeln gefragt |
| Release | **Entschieden 19.12.2026: erstes öffentliches Release (v0.2.0) nach Einrichtungsseite und OpenAI-Anbindung**; Firmware wird lokal gebaut, nicht in der GitHub Action |
| Arbeitsweise | **Freigabe 19.12.2026:** PRs mit grünen Prüfungen und Prüfprotokoll (CLAUDE.md) selbst mergen; ausgenommen CI, Infrastruktur, kostenpflichtige Dienste, echte OpenAI-Aufrufe |
| Design | **Entschieden 20.12.2026:** Entwurf 1 „Etikett auf Perforation“ (`docs/design/oberflaeche/`, Schriften Misc Fixed und Spleen) wird übernommen, als eigener PR mit Schriften als Bitmap-Atlas aus einem Skript (keine neue Abhängigkeit) |
| Release | **Entschieden 20.12.2026: v0.2.0 jetzt veröffentlichen**, mit dem Hinweis, dass echte OpenAI-Aufrufe noch nicht getestet sind |
| Web-Flasher | **Entschieden 20.12.2026:** PR #40 mergen, Browser-Test am Board folgt vor dem ersten Release-Lauf der Action |
| Zeit | **Entschieden 20.12.2026:** SNTP über `pool.ntp.org` nach dem WLAN-Aufbau stellt Systemzeit und Uhr (ESP-IDF-Funktion, keine neue Abhängigkeit) |
| Web-Ansicht, Transport | **Entschieden 20.12.2026:** HTTP mit PIN im Heimnetz (Klartext im eigenen WLAN), kein HTTPS |
| Benachrichtigungen | **Entschieden 20.12.2026:** nur lokal in der App, ohne Firebase |
| PC-Host | **Entschieden 20.12.2026: ausbauen**: Web-Oberfläche wie die Geräte-Ansicht, Gerät lädt Transkripte, Aufgaben und Termine mit hoch (Host transkribiert dann nicht selbst), Langzeitarchiv und Backup der Karte, Quelle für die Android-App |
| Löschfrist Ton | **Entschieden 20.12.2026:** in der App einstellbar, kein fester Wert im Gerät; Voreinstellung der App 7 Tage nach Empfangsbestätigung (Annahme) |
| Fragen, Kontext | **Entschieden 20.12.2026:** das Gerät schickt offene Aufgaben, Termine und per Stichwort gefundene Transkripte (Zeitraum aus der Frage), nicht das ganze Archiv |
| App-Signatur | **Entschieden 20.12.2026:** nur Debug-APK, keine Signatur; Releases enthalten die App erst, wenn Traum einen Schlüssel freigibt |

### Web-Ansicht am Gerät, Umsetzung Nr. 6 (20.12.2026)

- **Ablauf:** Menü „Web-Ansicht“ (Konsole `web`) schaltet WLAN ein, verbindet sich mit einem gespeicherten Netz, startet den Webserver (Port 80) und meldet `cerebro.local` per mDNS (ESP-IDF-Komponente `espressif/mdns`). Das Display zeigt Adresse, IP-Adresse und eine 6-stellige PIN. Ohne mDNS zeigt es die IP-Adresse als Adresse.
- **Ende:** 10 min ohne Zugriff, Taste am Gerät (Bildschirm verlassen), 5 falsche PIN-Eingaben insgesamt oder Beginn einer Aufnahme (kein Funk neben dem Mikrofon). Danach schaltet das Gerät den Funk ab. Kann kein Netz erreicht werden, erscheint die Meldung „Kein WLAN verbunden.“
- **Anmeldung:** `POST /api/login` mit der PIN als Körper liefert eine Sitzungskennung (16 Zufallsbyte, hex); alle weiteren Aufrufe tragen `Authorization: Bearer <Kennung>`. Bis zu vier Sitzungen gleichzeitig (Browser, App). Die PIN steht nur im Log, wenn die Web-Ansicht über die Konsole gestartet wurde (Prüfhilfe), Kennungen nie. Die 10 min zählen nur ab angemeldeten Zugriffen.
- **Schnittstelle** (dieselbe liest später die Android-App): `GET /` Seite, `GET /api/aufgaben`, `GET /api/termine`, `POST /api/erledigt` (Körper: Kennung des Eintrags, schreibt `erledigt.txt`), `GET /api/suche?q=`, `GET /api/aufnahmen`, `GET /api/aufnahme/<id>` (Text und Einträge), `GET /api/aufnahme/<id>/ton` (WAV). Aufnahme-Kennungen müssen dem Muster `JJJJMMTT-HHMMSS-xxxx` entsprechen, nur dann wird daraus ein Dateipfad.
- **Bildschirm der Dienste:** Die Meldungen „WLAN-Einrichtung“ und „Web-Ansicht“ stehen bis zum Ende des Dienstes (höchstens 11 min), nicht mehr nur 30 s wie gewöhnliche Meldungen. Vorher beendete das Schließen der Einrichtungsmeldung nach 30 s die Einrichtung.
- **Noch nicht enthalten:** Empfangsbestätigung und Löschen des Tons (kommt mit der App, Nr. 8), englische Texte der Seite (Nr. 7).

### OpenAI am Gerät, Umsetzung Nr. 3 (20.12.2026)

- **Ablauf:** Im Netz-Thread nach dem WLAN-Aufbau. Jede Aufnahme ohne `<id>.txt` geht an `/audio/transcriptions` (Multipart, Antwort als JSON, Feld `text`), danach das Transkript an `/chat/completions`; Ergebnis `<id>.txt` und `<id>.einordnung.json` im Format des Hosts. Ohne Netz holt der nächste Durchlauf (nach jeder Aufnahme, sonst alle 15 min) nach. Fragen werden nur transkribiert; ihre Antwort kommt mit Nr. 5.
- **Lange Aufnahmen:** Teile von höchstens 10 min (19,2 MB, Grenze der API 25 MB), Texte werden verbunden.
- **Gelesen, nicht geraten (OpenAI-Seiten vom 20.12.2026):** `gpt-transcribe` nimmt `response_format` `json` (`text` ist nur für whisper-1 belegt) und `languages` statt `language`; `json_schema` für `gpt-6-luna` ist nicht belegt. Deshalb: JSON aus der Antwort ziehen (erste `{` bis letzte `}`), Einträge prüfen und kürzen. `languages` sendet das Gerät vorerst nicht (Kodierung des Arrays im Multipart ist nicht belegt), die Erkennung läuft automatisch; die Spracheinstellung kommt mit Nr. 7.
- **Termine (22.12.2026):** Die Anweisung nennt den Wochentag der Aufnahme und die 14 Tage danach mit Datum. Die KI liefert je Eintrag zusätzlich `zeitangabe` (wie gesprochen) und `sicher`. Ein Datum übernimmt das Gerät nur, wenn es den Tag im Kalender gibt, `sicher` `true` ist und `uhr_sicher` nicht `false` ist. Sonst ist `faellig` `null` und die Zeitangabe steht in Klammern hinter dem Text. Ob `gpt-6-luna` die neuen Felder füllt, ist noch nicht mit einem echten Aufruf geprüft. Der Host (auslaufend) behält die alte Anweisung.
- **Fehler (22.12.2026):** Eine gescheiterte Aufnahme hält die anderen nicht mehr auf. Fehlertexte der API stehen nicht im Log (sie enthalten Schlüsselreste), nur Art und Code.

  | Fehler | Folge |
  |---|---|
  | 401, 403, 404, Guthaben (`insufficient_quota` oder Abrechnung, 400 und 429), falscher Modellname | trifft alle: Durchlauf endet, 6 h Pause |
  | 429, keine Verbindung, Karte voll | trifft alle: Durchlauf endet, 30 min Pause |
  | Aufnahme beginnt | Durchlauf endet, danach sofort weiter |
  | 408, 409, 5xx, Verbindung bricht nach dem Aufbau ab | nur diese Aufnahme wartet: 30 min, bei jedem weiteren Fehler doppelt so lang, höchstens 24 h; Aufnahmen ohne Fehler kommen zuerst. Zwei solche Fehler in Folge beenden den Durchlauf für 30 min |
  | Lesefehler der Karte | wie eine abgebrochene Verbindung |
  | andere 4xx, unbrauchbare Antwort, WAV fehlt oder ist zu kurz | `<id>.ki-fehler`, die Aufnahme wird nicht erneut gesendet (`ki-fehler-loeschen` hebt das auf). Trifft es zwei in Folge, bleibt die zweite ungesperrt und der Durchlauf endet für 30 min |

  Die Wartezeiten je Aufnahme stehen nur im RAM, ein Neustart versucht alles sofort wieder.
- **Konfiguration in NVS (nur Konsole):** `ki-modell stt|chat <name>`, `ki-basis <url>` (zum Testen gegen einen Nachbau, der Schlüssel geht an diese Adresse), `ki-kosten`, `ki` (jetzt verarbeiten), `ki-neu` (alle Ergebnisse und die Liste erledigter Aufgaben löschen).
- **Kosten:** Zähler je Monat in NVS (Sekunden Ton, Token), geschätzt nach den Preisen vom 19.12.2026, angezeigt auf der Einrichtungsseite; kein Abschalten.
- **Host und Gerät:** Hat das Gerät einen Schlüssel, darf der Host kein `OPENAI_API_KEY` haben, sonst wird jede Aufnahme zweimal transkribiert und bezahlt.
- **Funk:** Beginnt eine Aufnahme, schaltet die Hauptschleife das WLAN sofort ab (`esp_wifi_stop`). Der Netz-Thread schaltet es bis zum Ende der Aufnahme nicht wieder ein: Er prüft vor jedem Versuch und noch einmal direkt nach dem Einschalten (22.12.2026).
- **Zeit:** TLS prüft Aussteller und Namen der Zertifikate, **aber nicht das Ablaufdatum** (`CONFIG_MBEDTLS_HAVE_TIME_DATE` ist nicht gesetzt; Einschalten braucht einen Test am Board). Das Gerät stellt vor jedem Durchlauf die Systemzeit aus der Uhr (PCF85063). Das Gerät stellt die Systemzeit beim Start aus der Uhr (vor dem ersten Refresh). Die Uhr geht nach dem Bauzeitpunkt, bis ein Zeitgeber sie stellt; Nach dem WLAN-Aufbau stellt SNTP (`pool.ntp.org`) Systemzeit und Uhr (ab 20.12.2026).

### OpenAI-Modelle (Stand 19.12.2026, aus der Preis- und Abkündigungsseite von OpenAI gelesen)

| Aufgabe | Modell | Preis | Hinweis |
|---|---|---|---|
| Transkription | `gpt-transcribe` über `/v1/audio/transcriptions` | 0,0045 USD je Minute | Nachfolger von whisper-1, gpt-4o-transcribe und gpt-4o-mini-transcribe, die am 26.02.2027 abgeschaltet werden. Dateien bis 25 MB; die Parameter `languages` (statt `language`), `keywords` und `prompt` gelten für dieses Modell |
| Einordnung (Aufgaben, Termine, Titel) | günstigstes Text-Modell der mini/nano-Klasse, derzeit `gpt-6-luna` | 0,10 USD Eingabe, 0,50 USD Ausgabe je 1 Mio. Token | JSON-Schema-Ausgabe ist **nicht geprüft**; vor der Festlegung die Modellseite lesen |
| Sprachausgabe | **offen** | je Token statt je Minute | tts-1, tts-1-hd und gpt-4o-mini-tts werden am **06.01.2027** abgeschaltet (Nachfolger laut OpenAI: das Realtime-Modell `gpt-realtime-2.1-mini`, 20 USD je 1 Mio. Audio-Ausgabe-Token). Ein REST-Endpunkt für die Nachfolger ist nicht bestätigt |

Folgen für den Entwurf: Die Modellnamen stehen in der Konfiguration, nicht im Code, weil OpenAI Modelle im Halbjahrestakt abschaltet. Eine Sprachausgabe über die Realtime-API braucht eine Websocket-Verbindung vom Gerät und ist deutlich aufwendiger als ein einzelner HTTP-Aufruf; bis geklärt ist, wie das Gerät antwortet (Display, Ton aus der Konserve oder OpenAI-Stimme), bleibt Nr. 5 der To-do-Liste offen.

Quellen: developers.openai.com/api/docs/pricing, developers.openai.com/api/docs/deprecations, developers.openai.com/api/docs/guides/speech-to-text.

## Quellen

- Pala Note: Funktionen, Unterschiede und Bedienung (Zusammenfassung vom 08.12.2026)
- Cerebro Projektübersicht vom 08.12.2026 und Konzeptsammlung Rev 0.4 (`archiv/planung-2026-12/`)
- Hardware Rev H, Gesamtdokumentation (`archiv/hardware-rev-h/rev-h/README.md`)
- Gehäuse-Datenpaket 1.54G Rev 1.1 (`hardware/basis-board/`)
