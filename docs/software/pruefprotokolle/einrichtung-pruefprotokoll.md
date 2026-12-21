# Prüfprotokoll Einrichtungsseite (Nr. 2)

Stand 19.12.2026, Board Waveshare ESP32-S3-ePaper-1.54G (G-Panel), Firmware Branch `fw/einrichtung`.

## Aufbau

- Auslöser: Menü „WLAN“ (`Action::StartWifiSetup`) oder Konsole `einrichtung`.
- Das Gerät öffnet ein WPA2-WLAN `Cerebro-XXXX` (letzte zwei MAC-Bytes) mit zufälligem Passwort (10 Zeichen, ohne verwechselbare Zeichen). Name, Passwort und Adresse stehen auf dem Display.
- Seite unter `http://192.168.71.1` (Standardnetz von `esp-idf-svc`, nicht 192.168.4.1; die Firmware prüft die Adresse beim Start).
- Felder: bis zu drei WLAN-Netze, OpenAI-Schlüssel mit bestätigtem Datenschutzhinweis, optional PC-Host mit Token. Ein leeres Feld lässt den gespeicherten Wert stehen.
- Ende: nach dem Speichern (20 s Frist), bei Abbruch (Bildschirm verlassen), nach 10 min oder wenn eine Aufnahme läuft.

## Prüfung am Board (19.12.2026)

Der PC (Kabelnetz) wurde über den WLAN-Adapter mit dem Einrichtungs-WLAN verbunden, vorher die Routing-Metrik des WLAN-Adapters auf 9999 gesetzt, danach alles zurückgesetzt (Profil gelöscht, Metrik automatisch).

| Fall | Erwartung | Ergebnis |
|---|---|---|
| WLAN beitreten (WPA2) | verbunden, Adresse aus dem Netz 192.168.71.x | ok (PC bekam 192.168.71.2) |
| `GET /` | 200, Formular | ok, 2410 Byte |
| Schlüssel ohne bestätigten Hinweis | 400, nichts gespeichert | ok |
| Schlüssel ohne Form `sk-…` | 400 | ok |
| WLAN-Passwort mit 3 Zeichen | 400 | ok |
| Host-Adresse `ftp://…` | 400 | ok |
| Körper über 4 KB | 413 | ok |
| Gültiges Formular (Netz, Schlüssel, Hinweis bestätigt) | 200, gespeichert | ok |
| Seite danach | SSID sichtbar, Passwort und Schlüssel nicht in der Seite, Platzhalter „gespeichert“ | ok (0 Treffer für beide Werte) |
| Nach dem Speichern | WLAN schließt nach 20 s, Seite nicht mehr erreichbar | ok |
| Aufräumen | Testschlüssel und Test-WLAN per Konsole gelöscht (`schluessel -`, `wlan 1 -`) | ok |

Nach einem unabhängigen Review (drei Prüfer, je ein Gegenprüfer; alle sieben Befunde bestätigt) wurden behoben und am Board erneut geprüft:

| Fall | Erwartung | Ergebnis |
|---|---|---|
| Neue Host-Adresse ohne Token (das alte Token wäre an den fremden Host gegangen) | 400 | ok |
| NUL im Token zusammen mit gültigem Netz 1 | 400, Netz 1 danach leer (kein Teilschreiben) | ok |
| Host-Adresse mit 201 Zeichen | 400 | ok |
| Zeilenumbruch im Token (Header-Einschleusung) | 400 | ok |
| OpenAI-Schlüssel mit 200 Zeichen | 200, Seite zeigt „gespeichert“, Schlüssel steht nicht in der Seite | ok (vorher las `get_str` ihn mit 200-Byte-Puffer nicht zurück) |

Weitere Korrekturen aus dem Review, ohne eigenen Board-Test: Abbruch geht nicht mehr verloren, wenn der Netz-Thread beschäftigt ist (Flag wird beim Anfordern zurückgesetzt); das WLAN wird nach jeder Einrichtung gestoppt, auch nach einem Fehler; ein gleichzeitiger Weckruf für den Upload geht nicht verloren; bei einem Fehler mitten im Speichern werden die schon geschriebenen Werte zurückgesetzt; die Adresszeile auf dem Display überlappt die Fußzeile nicht mehr.

Log-Auszug (Zugang nur im Konsolenpfad, nie bei Start über das Menü):

```
I (16850) cerebro_fw::einrichtung: Einrichtung: WLAN Cerebro-0D25 offen, Seite unter http://192.168.71.1
I (14728) cerebro_fw::netz: Konsole: WLAN 1 gelöscht
```

## Nicht geprüft

- Anzeige des Zugangs auf dem E-Paper (nur im Test des Zeichenmoduls geprüft, nicht am Panel gesehen).
- Beitritt und Eingabe mit einem Handy; der Test lief mit `curl` vom PC.
- Rückkehr zum normalen Betrieb (Upload zum Host) nach der Einrichtung im Zusammenspiel mit einem echten Heimnetz.
- Abbruch durch Verlassen des Bildschirms am Gerät.
