# Fortschritt (To-do-Liste)

Stand 21.12.2026, nach den Entscheidungen vom 19.12. und 20.12. (Spezifikation 11). Wird nach jeder erledigten Aufgabe aktualisiert.

## Erledigt

F0 bis F4, F5 (Upload zum PC), F7 (Plugins), F8 Teil (Herunterfahren, Akkuwächter), Host H1 bis H6 (bleibt optional), Android-Grundversion (Java-WebView, wird durch Flutter ersetzt).

## Offen, in dieser Reihenfolge

| Nr. | Aufgabe | Stand |
|---|---|---|
| 1 | ES8311: Wiedergabe (Töne, WAV) und Mikrofon statt Prüfquelle | gemergt (#39), Hörprobe von Traum offen (`audio-pruefprotokoll.md`) |
| 1a | Neustart durch Interrupt-Watchdog während langer Aufnahmen | behoben mit `opt-level = 2` (#39), E6 bis E10 ohne Reset |
| 2 | Einrichtungsseite am Gerät: WLAN-Netze, OpenAI-Schlüssel, optional PC-Host | gemergt (#43), `einrichtung-pruefprotokoll.md`; Anzeige am Panel und Handy-Test offen |
| 3 | Am Gerät: Transkription (`gpt-transcribe`) und Einordnung (`gpt-6-luna`) über OpenAI direkt nach der Aufnahme, offline nachholen, Kostenanzeige | gemergt (#45), Prüfprotokoll `ki-pruefprotokoll.md`; echter Aufruf mit Schlüssel von Traum steht aus |
| 4 | Startbildschirm mit offenen Aufgaben und nächstem Termin | fertig (20.12.). Abhaken am Gerät offen: Geste noch nicht festgelegt, `daten.rs` führt `erledigt.txt` erst mit Web-Ansicht und App |
| 5 | Frage per RUNTER halten, Antwort auf dem Display; Tages- und Wochenbriefing auf Knopfdruck, optional feste Uhrzeit (Sprachausgabe später) | offen, braucht 3 |
| 6 | Web-Ansicht auf dem Gerät auf Abruf (PIN vom Display, `cerebro.local`, Suche, Anhören, Aufgaben, Kalender) | Code fertig, PR als Entwurf (21.12.), gebaut und ohne Board geprüft; **Prüfung am Board offen** (Board war nicht am PC), `web-pruefprotokoll.md`. Abhaken ist jetzt über die Web-Ansicht möglich |
| 6a | Neues Design (Entwurf 1) in die Oberfläche übernehmen | fertig (#49), alle 17 Szenen pixelgleich zum Entwurf. Lesbarkeit am Panel und englische Texte (Nr. 7) offen |
| 6b | SNTP stellt Systemzeit und Uhr | fertig, `zeit-pruefprotokoll.md` |
| 6c | PC-Host ausbauen (Web-Oberfläche, Upload der Transkripte, Archiv, Quelle für die App) | offen, nach Nr. 6 |
| 7 | Sprachen (Deutsch und Englisch, Tabelle erweiterbar), Datums- und Zeitformat | offen, läuft nebenher |
| 8 | Android-App (Flutter) mit Synchronisation, Ton-Übertragung (Löschfrist einstellbar) und Benachrichtigungen | offen, braucht 6 |
| 9 | Web-Flasher (GitHub Pages, Action bei Releases) | PR #40 wird gemergt (Entscheidung 20.12.), Flash-Test im Browser durch Traum vor dem ersten Release-Lauf; GitHub Pages auf „GitHub Actions“ stellen |
| 10 | F8 Ruhezustand mit Deep-Sleep, Ruhestrom (GPIO42 und GPIO46 festlegen) | offen |
| 11 | F9 Update per WLAN | offen |
| 12 | S/W-Board in Betrieb nehmen | bestellt, wartet auf Lieferung |

## Release

v0.2.0 nach Nr. 2 und 3 (Entscheidung 20.12.: jetzt veröffentlichen), Firmware lokal gebaut (`software/firmware/release-dateien.sh`), mit Prüfprotokoll.

## Fristen

- 06.01.2027: OpenAI schaltet `/v1/audio/speech` (tts-1, tts-1-hd, gpt-4o-mini-tts) ab. Sprachausgabe bleibt deshalb zurückgestellt.
- 26.02.2027: whisper-1 und gpt-4o-(mini-)transcribe enden. Die Firmware nutzt von Anfang an `gpt-transcribe`.

## Von Traum zu prüfen

- Hörprobe der Töne und der Wiedergabe.
- E-Paper zeigt den Einrichtungs-Bildschirm.
- Handy tritt dem Einrichtungs-WLAN bei, Schlüssel eingeben.
- Flashen im Browser (PR #40).
