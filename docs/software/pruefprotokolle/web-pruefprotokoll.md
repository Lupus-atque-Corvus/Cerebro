# Prüfprotokoll Web-Ansicht am Gerät (21.12.2026)

Aufbau: Board am PC (COM3), Firmware dieses PR, WLAN „Apfel“ (der PC hängt im selben Netz, Gerät 172.20.10.6), Konsolenbefehl `web` oder Menü, vom PC aus `curl` und `Invoke-RestMethod`. Für Aufgaben und Termine lief ein Nachbau der OpenAI-Endpunkte auf dem PC (`ki-basis` auf den PC gesetzt, Testschlüssel `sk-` plus 40 mal `T`); es ging nichts an OpenAI. Danach wurden die Testdaten gelöscht (`ki-neu`), `ki-basis` und der Schlüssel zurückgesetzt und das Board neu gestartet; es meldet 0 Aufgaben und 0 Termine.

## Am Board geprüft

| Prüfung | Ergebnis |
|---|---|
| Start per Konsole | `Web-Ansicht: bereit unter http://cerebro.local (172.20.10.6)`, PIN nur über die Konsole im Log |
| Start per Menü (4× RUNTER, REC; Menü ohne Plugins, Web-Ansicht ist Eintrag 4) | `Geste Rec Short: Bildschirm Message(WebView) … Aktion Some(StartWebView)`, danach `bereit unter …` |
| `cerebro.local` | `ping cerebro.local` antwortet von 172.20.10.6 (116 ms) |
| `GET /` | 200, `text/html`, 5820 Byte |
| `GET /api/aufgaben` ohne Anmeldung | 401 |
| `POST /api/login` | falsche PIN 401, richtige PIN 200 mit Kennung (32 Zeichen) |
| Fünf falsche PINs | 4× 401, 5. Eingabe 429, Log `beendet (zu viele falsche PINs)`, danach antwortet das Gerät nicht mehr (WLAN aus) |
| Aufgaben, Termine, Aufnahmen, Suche | mit Testdaten 10 Aufgaben, 10 Termine, 10 Aufnahmen; Suche „ZAHNARZT“ (Groß-/Kleinschreibung egal) findet, „gibtsnicht“ liefert leere Liste, Suche ohne Wort leere Liste |
| Detail `/api/aufnahme/<id>` | Text und Einträge der Aufnahme, `hat_ton` |
| Ton `/api/aufnahme/<id>/ton` | 200, `audio/wav`, Datei vollständig (165 932 Byte, RIFF-Länge passt; 38 389 804 Byte einer 20-min-Aufnahme in 120 s, 320 kB/s); der Server sendet in Blöcken (`Transfer-Encoding: chunked`) |
| Ungültige Kennungen | `../../x`, `..%2F..%2Fx`, `<id>/../../x`, `<id>/ton/x`, Kennung mit `zzzz` alle 404 |
| Abhaken `POST /api/erledigt` | 200, Eintrag verschwindet aus der Liste, zweites Abhaken 200 (idempotent); Termin oder unbekannte Kennung 404 |
| Abhaken überlebt Neustart | nach `espflash reset` fehlt der abgehakte Eintrag weiter (10 offen = 11 Aufnahmen minus 1) |
| Ende durch Taste | Menüweg, Meldung stand 67 s (mehr als 30 s), HOCH: `Web-Ansicht: beendet (abgebrochen)`, Server aus |
| Ende durch Aufnahme | `rec kurz`: `beendet (Aufnahme läuft)` 250 ms nach der Geste, Aufnahme lief normal, gespeichert (9776 ms) |
| Ende nach 10 min ohne Zugriff | letzter Zugriff 00:40:05, `beendet (Zeit abgelaufen)` um 00:50:06 |
| Heap während der Ansicht | intern frei 51 bis 70 KB, kleinster Wert 27 KB (nach dem Ende 78 KB frei) |
| Einrichtungsmeldung | steht bis zum Ende des Dienstes (Zustandsautomat getestet; am Board lief die Einrichtung per Konsole mit gespeichertem Schlüssel, Ende `beendet (gespeichert)`) |

```
I (1258119) cerebro_fw: Geste Rec Short: Bildschirm Message(WebView), Rückmeldung Some(Click), Aktion Some(StartWebView)
I (1261662) cerebro_fw::netz: Netz: verbunden mit Netz 1
I (1261671) cerebro_fw::web: Web-Ansicht: bereit unter http://cerebro.local (172.20.10.6)
I (1325046) cerebro_fw: Geste Up Short: Bildschirm Start, Rückmeldung Some(Click), Aktion None
I (1325171) cerebro_fw::web: Web-Ansicht: beendet (abgebrochen)

I (1396265) cerebro_fw: Geste Rec Short: Bildschirm Start, Rückmeldung Some(Click), Aktion Some(StartRecording { plugin: 0, once: false })
I (1396515) cerebro_fw::web: Web-Ansicht: beendet (Aufnahme läuft)
I (1396576) cerebro_fw::aufnahme: Aufnahme gestartet (Plugin auto, Mikrofon)

W (79415) cerebro_fw::web: Web-Ansicht: falsche PIN (5 von 5)
I (79587) cerebro_fw::web: Web-Ansicht: beendet (zu viele falsche PINs)

I (656337) cerebro_fw::web: Web-Ansicht: beendet (Zeit abgelaufen)
```

## Ohne Board geprüft

| Prüfung | Ergebnis |
|---|---|
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (`software/`) | grün (Core 135, epd 22, Host 36 + 1 ignoriert, Vorschau 2) |
| Firmware: `cargo fmt --check`, `cargo clippy --release -- -D warnings`, `cargo build --release` | grün, Image 2,0 MB (50,9 % der Partition) |
| ESP-IDF-Komponente `espressif/mdns` | Version 1.16.1 laut `components_esp32s3.lock` |
| Seite `web_ansicht.html` im Browser (Firefox ohne Fenster) gegen einen Nachbau der Schnittstelle | Anmeldung, Aufgaben, Abhaken, Termine (Vergangenes ausgeblendet), Aufnahmen, Suche, Detail, Audio und Download-Link; `<b>` im Text erscheint als Text |
| Bildschirm „Web-Ansicht“ | `docs/software/ui/18-web-zugang.png`, Snapshot-Test |

## Nicht geprüft

- **Anzeige am Panel:** Ich sehe das Panel nicht. Der Bildschirm mit Adresse und PIN, die Lesbarkeit und der Ablauf der Refreshs müssen von Traum angesehen werden.
- **Kein WLAN erreichbar:** Die Fehlermeldung „Kein WLAN verbunden.“ ist nicht ausgelöst worden (dafür müsste das gespeicherte Netz fehlen oder ausgeschaltet sein).
- **Seite im Browser am Gerät:** Die Seite lief nur gegen den Nachbau; vom Gerät geliefert und im Handy-Browser bedient wurde sie nicht. Bedienung mit Tastatur und Screenreader nicht geprüft.
- **Bei Test hängengeblieben:** `erledigt.txt` auf der Karte enthält eine Testkennung (`20261220-231548-e4cd#1`); sie betrifft nur diesen Eintrag der Testläufe.

## Bekannte Grenzen

- HTTP im Klartext im Heimnetz (Entscheidung 20.12.2026); wer im Netz mitliest, sieht PIN, Kennung und Inhalte.
- Fehlversuche zählen für alle Geräte im Netz zusammen; wer im Heimnetz fünfmal falsch rät, beendet die Ansicht.
- Die Seite ist nur Deutsch (Nr. 7).
- Der Ton kommt ohne Längenangabe; der Browser kann bei langen Aufnahmen erst nach dem vollständigen Laden abspielen (20 min Ton brauchen rund 2 min).
- Die Empfangsbestätigung der App und das Löschen des Tons fehlen noch (Nr. 8).
- Während der Ansicht ruht die KI-Verarbeitung (der Netz-Thread ist belegt), nach dem Ende holt sie nach.
- `ki-neu` lädt die Anzeige nicht neu; Aufgaben aus gelöschten Ergebnissen verschwinden erst beim nächsten Neustart oder nach der nächsten KI-Verarbeitung.
