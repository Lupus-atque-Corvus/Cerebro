# Prüfprotokoll Nr. 3: OpenAI am Gerät (20.12.2026)

Aufbau: Board mit USB-Serial-JTAG an COM3, WLAN „Apfel“ (Handy-Hotspot, 2,4 GHz, Kanal 6), PC im selben Netz. Es wurde **kein echter OpenAI-Schlüssel benutzt**. Im NVS stand der Testschlüssel `sk-` plus 40 mal `T`, über die Einrichtungsseite eingegeben und danach mit `schluessel -` gelöscht.

Zwei Prüfwege:
1. **Nachbau der Endpunkte auf dem PC** (`ki-mock.py`, Python, prüft Kopf, Multipart und WAV-Kopf, antwortet mit festem Text). Das Gerät zeigt per `ki-basis http://172.20.10.2:8766/v1` dorthin.
2. **Echter TLS-Aufbau zu `api.openai.com` mit dem falschen Schlüssel.** OpenAI muss mit 401 antworten. Das kostet nichts.

Firmware: `opt-level = 2`, `serde_json` neu, ESP-IDF v5.5.5, Zertifikatspaket von ESP-IDF.

## Ergebnisse

| Nr. | Prüfung | Ergebnis |
|---|---|---|
| K1 | Aufnahme von 8 s, danach selbsttätig Transkription und Einordnung | bestanden: gespeichert bei 19,3 s, WLAN verbunden bei 23,4 s, `transkribiert, 41 Zeichen` bei 25,4 s, `eingeordnet, 2 Einträge` bei 25,6 s |
| K2 | Aufnahme von 20 min (38,4 MB) wird in zwei Teile geschnitten | bestanden: Anfragen mit 19 200 275 und 19 190 035 Byte, im Nachbau `wav=19200044`, `datenlaenge_kopf=19200000`, `stimmt=True` (zweiter Teil ebenso), danach eine Einordnung |
| K3 | Kopf und Multipart | bestanden: `Authorization` stimmt, `model=gpt-transcribe`, `model=gpt-6-luna`, Zeitpunkt der Aufnahme im Prompt (`2026-12-20T01:45:19+01:00`, Systemzeit aus der Uhr stimmt) |
| K4 | Nachbau antwortet 401 | bestanden: genau eine Anfrage, Log `OpenAI 401 (invalid_request_error/invalid_api_key): Schlüssel abgelehnt …, nächster Versuch in 360 min`, danach auf `ki` kein weiterer Upload. Der Meldungstext der API steht nicht im Log |
| K5 | Aufnahme startet, während der Upload auf die Antwort wartet (Nachbau antwortet 30 s später) | bestanden: Befehl bei 14,1 s, `wifi: run -> init` bei 14,7 s, `KI: Aufnahme läuft, nächster Versuch in 0 min`, bei der Aufnahme (14,7 s bis 20,2 s) kein Funk. Danach WLAN wieder an (22,7 s), beide Aufnahmen verarbeitet |
| K6 | TLS zu `api.openai.com` mit falschem Schlüssel | bestanden: `esp-x509-crt-bundle: Certificate validated`, Antwort 401 `invalid_api_key` |
| K7 | Kostenzähler | bestanden: nach K1 bis K3 `41 min Aufnahme, geschätzt 0,18 USD`; `ki-neu` setzt auf null |
| K8 | Eingaben der Konsole | bestanden: `ki-basis http://8.8.8.8/v1` und `ftp://x` abgelehnt, Modellname mit Anführungszeichen abgelehnt, lokale Adresse angenommen |
| K9 | Gegenprüfung des Codes (drei Reviewer, einer pro Bereich, danach ein Verifizierer je Bereich) | sieben bestätigte Befunde behoben: Teilergebnisse gesichert, Wartezeiten nach Fehlern, harte Funkabschaltung, Systemzeit beim Start, `ki-basis` nur https oder lokal, Modellname eingeschränkt, `ki-fehler-loeschen` |

Speicher: kleinster freier interner Heap während TLS **25 KB** (vorher 51 KB ohne TLS, 38 KB mit unverschlüsseltem Nachbau). Es lief, aber mit wenig Reserve; die Aufnahme läuft nie gleichzeitig mit dem WLAN.

Befund am Rand: Der Handy-Hotspot antwortete dem ersten Suchlauf des Geräts in 2 von 4 Versuchen nicht (`ESP_ERR_TIMEOUT`, kein `state: init -> auth`). Seit diesem Stand versucht das Gerät jedes Netz zweimal.

## Nicht geprüft

- **Echte Antworten von `gpt-transcribe` und `gpt-6-luna`.** Der Nachbau liefert nur das, was die Dokumentation beschreibt. Ob die API `gpt-6-luna` ohne `response_format` ein JSON liefert, das `entries()` lesen kann, zeigt erst ein echter Aufruf. Auch ob `reasoning_effort` oder `max_completion_tokens` nötig sind, ist offen (nicht belegt).
- **Preisschätzung** gegen eine echte Rechnung.
- Verhalten bei 429 mit `insufficient_quota` und bei 5xx gegen die echte API (der Nachbau kennt 500 und `muell`, beide Läufe wurden nicht ausgeführt).
- Handy-Test der Einrichtungsseite (hier per PC).
- Heap bei TLS während Anzeige-Refresh (E-Paper) und Aufnahme gleichzeitig: Aufnahme und Funk schließen sich aus, ein Refresh während TLS ist nicht gemessen.

## Wiederholen

```
python ki-mock.py ok            # Nachbau, Schlüssel sk- + 40 mal T
ki-basis http://<PC-IP>:8766/v1 # Konsole des Geräts
rec kurz / rec kurz             # Aufnahme, danach selbsttätige Verarbeitung
ki-neu                          # Ergebnisse und Zähler löschen
ki-basis -                      # zurück zu api.openai.com
```
