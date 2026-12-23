# Prüfprotokoll: Aufnahmen sicher speichern und verarbeiten

Stand: 23.12.2026. **Am Board teilweise ausgeführt**, Rest offen (leere Felder). Die reinen Regeln (Wiederherstellung, Platz, Fehlerarten, Wartezeiten, Netzreihenfolge, Kalender) sind am PC getestet (`cargo test --workspace` in `software/`). Dieses Protokoll enthält, was nur am Board zu sehen ist. Ergebnisfelder leer lassen, bis die Prüfung gelaufen ist.

| | |
|---|---|
| Datum | 23.12.2026 |
| Board, Panel | 1.54G mit altem Farbpanel, ohne Zusatzplatine, Akku 3,55 bis 3,80 V, USB |
| Karte (Hersteller, Größe, FAT32) | |
| Commit | 75739a4 (Branch `fw/rev-k-pins`), Mikrofontest mit Puffer 64 Blöcke |

## Vorbereitung

1. Flashen und Monitor öffnen: `cargo run --release` in `software/firmware/`. Im Monitor löst **Strg+R** einen harten Reset aus (kein geordnetes Ende).
2. Befehle in den Monitor tippen, Eingabetaste am Ende. `rec kurz` startet und beendet eine Aufnahme. `ki` verbindet das WLAN nur, wenn etwas wartet (Aufnahme ohne Transkript, Host oder fälliger Zeitabgleich); nach jedem Neustart ist der Zeitabgleich fällig.
3. `test quelle zaehler` nimmt einen Zähler statt Ton auf; `pruefe` meldet dann jede fehlende oder doppelte Probe als Sprung. `test quelle mikro` schaltet zurück.
4. Karte am PC lesen: Aufnahmen liegen unter `cerebro/aufnahmen/<Tag>/`.

Nachbau der OpenAI-Schnittstelle für die Abschnitte D und F (kein echter Aufruf, keine Kosten). Als `nachbau.py` außerhalb des Repos ablegen, `python nachbau.py` startet ihn. Er antwortet auf die zuerst gesendete Aufnahme immer mit 500, auf alle anderen mit einem Ergebnis:

```python
import json
from http.server import BaseHTTPRequestHandler, HTTPServer

first = None
ENTRY = {"art": "termin", "text": "Zahnarzt", "faellig": "2027-01-04", "zeitangabe": "Montag in zwei Wochen", "sicher": True}

class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        global first
        size = int(self.headers["Content-Length"])
        body = self.rfile.read(size)
        status, reply = 200, {"text": "Montag in zwei Wochen Zahnarzt"}
        if self.path.endswith("/audio/transcriptions"):
            first = first or size
            if size == first:
                status, reply = 500, {"error": {"type": "server_error", "code": None}}
        else:
            print(json.loads(body)["messages"][1]["content"])
            content = json.dumps({"eintraege": [ENTRY]})
            reply = {"choices": [{"message": {"content": content}}], "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        data = json.dumps(reply).encode()
        self.send_response(status)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)
        print(self.path, size, status, flush=True)

HTTPServer(("0.0.0.0", 8766), Handler).serve_forever()
```

Am Gerät dazu ein Testschlüssel über die Einrichtungsseite (`sk-` und 40-mal `T`, nie ein echter) und `ki-basis http://<PC-IP>:8766/v1`. Danach zurück: `ki-basis -` und `schluessel -`.

## A. Stromausfall und Abbruch

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| A1 | `test quelle zaehler`, `rec kurz`, 20 s warten, Strg+R | Nach dem Neustart `Wiederherstellung: 1 abgebrochene Aufnahmen fertiggestellt`. Auf der Karte WAV mit mindestens rund 10 s Ton, JSON mit passender `dauer_ms` und `"sync": "wartet"` | bestanden: Reset nach mehr als 10 s Aufnahme, danach `1 abgebrochene Aufnahmen fertiggestellt`. Inhalt der geretteten WAV und JSON noch nicht am PC geprüft |
| A2 | wie A1, aber Strg+R schon 2 s nach dem Start | `0 abgebrochene Aufnahmen`, kein JSON ohne Ton, keine Warnung `Wiederherstellung gescheitert` | bestanden: Reset rund 3 s nach dem Start, danach `0 abgebrochene Aufnahmen`, keine Warnung |
| A3 | wie A1 nach 20 s, aber USB und Akku gleichzeitig trennen | wie A1; fehlende Zeit am Ende notieren (höchstens rund 5 s plus Puffer) | |
| A4 | Nach A1 `web`, Liste der Aufnahmen öffnen | Aufnahme steht mit Dauer in der Liste und lässt sich abspielen | |
| A5 | Nach A1 mit eingerichtetem Host warten | `Netz: <id> hochgeladen` | |
| A6 | `test quelle zaehler`, `rec kurz`, 20 min warten, `rec kurz`, `pruefe` | Sprünge 0, keine Warnung `Puffer voll`. `längster Schreibvorgang` enthält jetzt das Sichern: Wert notieren, er muss deutlich unter 8 s liegen | **bestanden mit 64 Blöcken Puffer** (`8c88c87`): 1205,9 s, `pruefe` meldet Sprünge 0 und Kopf ok, kein `Puffer voll`, längster Schreibvorgang 3158 ms. Erster Lauf mit 16 Blöcken nicht bestanden: 1210,7 s aufgenommen, ab 795 s fünfmal `Puffer voll`, längster Schreibvorgang 3191 ms. |
| A7 | Reset direkt neu starten (A1 ohne neue Aufnahme) | `0 abgebrochene Aufnahmen`, vorhandene Dateien unverändert | bestanden: `0 abgebrochene Aufnahmen` |
| A8 | Start mit mehr als 20 Aufnahmen auf der Karte, eine davon wie A1 abgebrochen; danach eine Aufnahme. Zeit zwischen `Karte: ... MB frei` und `Wiederherstellung: ...` sowie `Stapelreserve Haupttask` notieren | Zeit je 100 Aufnahmen notieren (so lange reagiert das Gerät beim Start nicht). Stapelreserve deutlich über 0, kein Neustart | teilweise: rund 24 Aufnahmen, 271 ms zwischen `Karte` und `Wiederherstellung`; Stapelreserve Haupttask 2744 B, kein Neustart. Die Kombination mit einer abgebrochenen Aufnahme lief nur mit rund 20 |
| A9 | Zeit zwischen `Motor aus` nach dem Startmuster und `Aufnahme gestartet` notieren, fünf Aufnahmen | Kopf und JSON werden davor gesichert; erst danach läuft der Ton. Die LED leuchtet ab dem Startmuster ohne Lücke | 211 bis 218 ms bei vier Aufnahmen, LED ohne Lücke laut Log |

## B. Codec-Ausfall

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| B1 | Firmware mit absichtlich falscher ES8311-Adresse bauen (nur lokal, nicht committen), `rec kurz` | Beim Start `Audio nicht verfügbar, keine Aufnahme möglich`, bei REC `Aufnahme abgelehnt: kein Codec`, Fehlermeldung auf dem Display, LED bleibt aus, keine neue Datei | |
| B2 | danach `test quelle zaehler`, `rec kurz`, 5 s, `rec kurz`, `pruefe` | Aufnahme mit `Prüfquelle` im Log, Sprünge 0 | |

## C. Platz auf der Karte

Karte am PC mit einer Fülldatei belegen, zum Beispiel `fsutil file createnew D:\fuell.bin <Byte>`. `karte` zeigt den freien Platz.

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| C1 | Start mit fast leerer Karte, Zeile `Karte: ... MB frei, ermittelt in ... ms` lesen | Dauer notieren | |
| C2 | rund 9 MB frei, `test quelle zaehler`, `rec kurz`, laufen lassen | Ende von selbst nach rund 160 s, Meldung „Die microSD-Karte ist voll.“, danach `pruefe`: Kopf ok, Sprünge 0; JSON vorhanden | |
| C3 | unter 8 MB frei, `rec kurz` | `Aufnahme abgelehnt: Karte fast voll`, Meldung auf dem Display, keine neue Datei | |
| C4 | unter 1 MB frei, eine wartende Aufnahme, Nachbau an, `ki` | `KI: Karte voll, nächster Versuch in 30 min`, im Nachbau kommt **keine** Anfrage an | |

## D. Eine gescheiterte Aufnahme hält die anderen nicht auf

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| D1 | WLAN aus (Hotspot aus), zwei Aufnahmen verschiedener Länge (5 s und 10 s). Nachbau und WLAN an, `ki` | erste: `später: OpenAI antwortet 500 (server_error/-), nächster Versuch in 30 min`; zweite: `transkribiert`, `eingeordnet, 1 Einträge` | |
| D2 | direkt danach zweimal `ki` | Im Nachbau keine weitere Anfrage für die erste Aufnahme | |
| D3 | 30 bis 45 min warten | genau ein neuer Versuch, `nächster Versuch in 60 min` | |
| D4 | Host einrichten (`host http://<PC-IP>:8484 <token>`, auf dem PC `cerebro-host` ohne `OPENAI_API_KEY`). Zwei wartende Aufnahmen, WAV der älteren am PC von der Karte löschen, Neustart | ältere: `Upload ... gescheitert, nächster Versuch in 30 min: Datei: ...`; neuere: `hochgeladen` | |
| D5 | Kopflänge einer wartenden WAV am PC ändern (Byte 40 bis 43), Neustart, danach noch eine Aufnahme | `Host antwortet 422` genau einmal, der Ton geht beim zweiten Durchlauf nicht noch einmal hinaus | |
| D6 | Host am PC beenden, Aufnahme machen, Host wieder starten, neue Aufnahme | erster Durchlauf `Durchlauf beendet: Netz: ...`, danach beide `hochgeladen` ohne 30 min Wartezeit | |

## E. Funk, LED und WLAN

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| E1 | nur ein nicht erreichbares Netz eingerichtet. `ki` oder Neustart, während der Suche `rec kurz`, mindestens 40 s aufnehmen, `rec kurz` | Nach dem Aufnahmestart kein weiteres `wifi:mode : sta` und kein neuer Versuch; `WLAN-Suche abgebrochen` | |
| E2 | E1 fünfmal, dabei REC sofort nach dem Beginn der Suche und während des Suchlaufs drücken | wie E1; danach startet die Suche nach der Aufnahme wieder (Netz-Thread hängt nicht) | |
| E3 | wie E1 mit `einrichtung` und sofort `rec kurz` | `Einrichtung: beendet (Aufnahme läuft)` oder `Einrichtung gescheitert: Aufnahme läuft, kein Funk`; kein Funk während der Aufnahme | |
| E4 | `rec kurz`, dann `test aufnahme aus` | `Aufnahme läuft, die LED bleibt an`; LED leuchtet weiter (ohne eingelötete LED: im Log keine Zeile `LED aus`) | |
| E5 | `rec kurz` zum Beenden, `test aufnahme an`, `test aufnahme aus` | LED an, LED aus | |
| E6 | Platz 1 und 2 nicht erreichbar, Platz 3 erreichbar; Neustart | Suchlauf, dann `verbunden mit Netz 3`; Zeit vom Beginn bis `verbunden` notieren | |
| E7 | Neustart ohne Änderung | sofort Netz 3, kein Versuch mit Netz 1 oder 2; Zeit notieren | |
| E8 | E6 und E7 mit Handy-Hotspot, dazu ein Netz mit verstecktem Namen | Hotspot im zweiten Versuch oder nach dem Suchlauf; verstecktes Netz als letztes | |
| E9 | Einrichtungs-WLAN über das Menü öffnen, mit einer Taste verlassen, eine Aufnahme machen (Platz des letzten Netzes vorher mit `wlan <n> -` löschen, damit der Suchlauf zuerst kommt) | Suchlauf und Verbindung gehen auch nach dem Einrichtungs-WLAN | |

## F. Termine und Uhr

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| F1 | nach einem Zeitabgleich (`Zeit: per SNTP gestellt`) Neustart | `Uhr: ..., per Zeitserver gestellt: true` | |
| F2 | Aufnahme mit gestellter Uhr, Nachbau an | JSON mit `"uhr_sicher": true`. Der Nachbau zeigt den Kalender mit richtigem Wochentag und 14 Folgetagen. `<id>.einordnung.json` mit `"faellig":"2027-01-04"` | |
| F3 | USB und Akku trennen, bis die Uhr steht, WLAN aus, starten, aufnehmen, dann WLAN an | beim Start `auf Bauzeitpunkt gestellt`, JSON mit `"uhr_sicher": false`. Nach dem Zeitabgleich im Nachbau `Aufnahmezeitpunkt: unbekannt` ohne Kalender, in der Einordnung `"faellig":null` und Text `Zahnarzt (Montag in zwei Wochen)` | |
| F4 | nach F3 neu aufnehmen | JSON mit `"uhr_sicher": true` | |
| F5 | echter Aufruf mit `gpt-6-luna`: ein fester Termin, ein unsicherer („irgendwann nächste Woche“) | `zeitangabe` und `sicher` sind gefüllt. **Kostet Geld, nur nach OK von Traum** | |

## Log-Auszug

Am Board gefunden und behoben (`75739a4`): Der Audioteil (GPIO42) war beim Start stromlos und hielt SDA und SCL auf LOW; beim Einschalten nach dem Einhängen fiel die Karte aus; die Uhr stand im 12-Stunden-Betrieb.

```
bus: MESS ohne 1: SDA/SCL/42 (0, 0, 1) -> Err(ESP_ERR_TIMEOUT (error code 263))   (Messcode, nicht im Repo)
bus: MESS mit 1: SDA/SCL/42 (1, 1, 0) -> Ok(()) [4f] 581 us
diskio_sdmmc: sdmmc_read_blocks failed (0x107)                                    (vor der Korrektur)
Uhr: Control_1 war 0x4f, zurückgesetzt: true

I (4088) Karte: Some(30611) MB frei, ermittelt in 3 ms                            (A1)
I (4344) Wiederherstellung: 1 abgebrochene Aufnahmen fertiggestellt
I (4321) Wiederherstellung: 0 abgebrochene Aufnahmen fertiggestellt               (A2)
W (795173) Aufnahme: Puffer voll, Ton kann verloren gehen                         (A6)
I (1245336) Aufnahme gespeichert: 20261223-005415-b857 (1210721 ms, 38744914 Byte Ton, längster Schreibvorgang 3191 ms)

I (1215492) Aufnahme gespeichert: 20261223-012014-54cd (1205879 ms, 38590834 Byte Ton, längster Schreibvorgang 3158 ms)   (A6, 64 Blöcke)
I (1249226) Aufnahme prüfen: Datei 38590878 Byte, Kopf ok (Länge 38590834), 19295417 Proben = 1205963 ms, Sprünge im Zähler: 0
```

Dazu 172 s mit Zählerquelle über einen vollen Bildaufbau (Treiber fürs alte Panel): Sprünge 0, längster Schreibvorgang 81 ms. Mikrofon 14,9 s: 238592 Proben, Pegel Spitze 269, Kopf ok.
