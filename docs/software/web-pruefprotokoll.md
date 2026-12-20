# Prüfprotokoll Web-Ansicht am Gerät (20.12.2026)

**Stand: nicht am Board geprüft.** Das Board war beim Abschluss nicht am PC (COM3 fehlte, `espflash` meldete „No serial ports could be detected“). Dieser Stand ist gebaut und geprüft, soweit es ohne Gerät geht; die Prüfung am Gerät steht aus, der PR bleibt bis dahin ein Entwurf (CLAUDE.md: Hardware-Teile erst mit Log-Auszug vom Board mergen).

## Ohne Board geprüft

| Prüfung | Ergebnis |
|---|---|
| `cargo fmt --all --check` (`software/`) | grün |
| `cargo clippy --workspace --all-targets -- -D warnings` | grün |
| `cargo test --workspace` | Core 135, epd 22, Host 36 (1 ignoriert), Vorschau 2 (Snapshots), alle grün |
| Firmware: `cargo fmt --check`, `cargo clippy --release -- -D warnings`, `cargo build --release` | grün, Image 2,79 MB |
| ESP-IDF-Komponente `espressif/mdns` | wird aufgelöst (Version 1.16.1 laut `components_esp32s3.lock`) und mitgebaut |
| Seite `web_ansicht.html` im Browser (Firefox ohne Fenster) gegen einen Nachbau der Schnittstelle | Anmeldung (falsche PIN abgewiesen, richtige angenommen), Aufgaben, Abhaken, Termine (Vergangenes ausgeblendet), Aufnahmen, Suche, Detail mit Audio und Download-Link; `<b>` in einem Text erscheint als Text, nicht als Markup |
| Bildschirm „Web-Ansicht“ (Adresse, IP, PIN) | `docs/software/ui/18-web-zugang.png`, Snapshot-Test; Menü Seite 2 geändert (`04-menue-seite-2.png`) |
| Zustandsautomat | Tests: Menüpunkt löst `StartWebView` aus; Meldung bleibt über 30 s stehen, `ServiceEnded` schließt sie; WLAN-Einrichtung ebenso |
| PIN, Kennung, Gleichheit, Aufnahme-Kennung | Tests in `cerebro-core/src/web.rs` (Pfadtricks wie `../` werden abgewiesen) |
| Termine sortieren, Suchausschnitt | Tests in `cerebro-host/src/daten_tests.rs` |

## Am Board zu prüfen (offen)

Aufbau: Board im WLAN „Apfel“ (der PC hängt im selben Netz), Konsole `web`, dann vom PC aus `curl`.

1. Start: Log „Web-Ansicht: bereit unter http://cerebro.local (<IP>)“; die PIN erscheint nur über die Konsole (`web`) im Log, sonst nur auf dem Display.
2. `cerebro.local` löst vom PC auf (`ping cerebro.local`). Wenn nicht: Log „mDNS“ prüfen; die Seite ist dann über die IP erreichbar, das Display zeigt die IP ohnehin in der letzten Zeile.
3. `GET /` liefert die Seite. `GET /api/aufgaben` ohne Anmeldung liefert 401.
4. `POST /api/login`: falsche PIN 401, richtige PIN 200 mit Kennung; nach fünf falschen Eingaben 429 und die Ansicht endet (Log „zu viele falsche PINs“).
5. Mit Kennung: `/api/aufgaben`, `/api/termine`, `/api/aufnahmen`, `/api/suche?q=…`, `/api/aufnahme/<id>`, `/api/aufnahme/<id>/ton` (WAV, `Content-Length` stimmt, Wiedergabe in der Seite), `POST /api/erledigt` (Eintrag verschwindet, `erledigt.txt` auf der Karte wächst um eine Zeile).
6. `/api/aufnahme/../../x` und andere ungültige Kennungen liefern 404 und lesen keine Datei.
7. Ende: Taste am Gerät, 10 min ohne Zugriff, Beginn einer Aufnahme (`rec kurz`): jeweils Log „beendet (…)“, WLAN aus, Display zurück auf Start.
8. Kein WLAN erreichbar: Meldung „Kein WLAN verbunden.“ auf dem Display.
9. Menü: Eintrag „Web-Ansicht“ (Seite 2), PIN-Bildschirm am Panel lesbar, Bildschirm bleibt stehen (nicht nach 30 s weg), Refresh-Abfolge in Ordnung.
10. Speicher: freier Heap im Statuslog während der Ansicht und nach dem Ende.
11. Die Einrichtungsmeldung bleibt jetzt ebenfalls bis zum Ende des Dienstes stehen (vorher schloss sie nach 30 s und beendete die Einrichtung).
12. Seite auf dem Handy: Anmeldung, Bedienung mit Tastatur und Screenreader nicht geprüft.

## Bekannte Grenzen

- HTTP im Klartext im Heimnetz (Entscheidung 20.12.2026); wer im Netz mitliest, sieht PIN, Kennung und Inhalte.
- Fehlversuche zählen für alle Geräte im Netz zusammen.
- Die Seite ist nur Deutsch (Nr. 7).
- Ton wird als ganze Datei geladen (kein Bereichsabruf); bei langen Aufnahmen dauert das Anhören im Browser entsprechend, bis es startet.
- Die Empfangsbestätigung der App und das Löschen des Tons fehlen noch (Nr. 8).
