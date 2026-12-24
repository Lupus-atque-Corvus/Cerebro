# Prüfprotokoll: Panel GDEY029T94 am 1.54G

Stand: 24.12.2026. Board Waveshare ESP32-S3-ePaper-1.54G, nur USB, ohne Akku und ohne Zusatzplatine. Checkliste: `../display-gdey029t94.md`. Bildaufbau und Zeiten liefen mit Commit `fdd11b9`, danach wurde die Bildlage korrigiert.

| Nr. | Prüfung | Ergebnis |
|---|---|---|
| 1 | Aufdruck | Aufkleber „029BN-T94-D2 / N2B4D04“, Flexleitung „FPC-A005 20.06.15“ |
| 2 | Vergleich mit der alten Flexleitung (FPC-8101), Foto | je 24 Kontakte auf der Bildseite, Pin 1 bei beiden links; Dicke nicht gemessen |
| 3 | Stromlos an J10: Pin 15 zu 16, Pin 8 und 17 zu GND, Pin 3 zu GND rund 3 Ω | alle vier passen (gemessen von Traum, ohne Einzelwerte) |
| 4 | Voll-Refresh | 1852 ms, kein Timeout |
| 5 | Teil-Refresh, fünf in Folge | je 599 ms |
| 6 | Refresh nach fünf Teil-Refreshs | voll, 1852 ms |
| 7 | Bild, Foto | scharf, nicht gespiegelt, kein Versatz sichtbar, Tastenreiter am rechten Rand |
| 8 | Lage mit `fdd11b9` | stand mit USB-C oben auf dem Kopf; in `pack_bw` um 180° gedreht |
| 9 | Lage nach der Korrektur, Foto vom 25.12.2026 | mit USB-C oben richtig herum, Kerben an beiden Rändern, Tastenreiter rechts |

Offen: L9 (kein Aufdruck gesucht), VGH und VGL (J10 liegt unter dem gefalteten Panel), Pegel der Steuerleitungen nach dem Refresh, Geisterbilder nach längerem Betrieb.

## Log-Auszug

```
I (43544) Anzeige: Refresh 57 bei 26.37 °C
I (45397) Anzeige: fertig nach 1852 ms
I (45997) Anzeige: Refresh 58 bei 26.39 °C
I (46598) Anzeige: fertig nach 599 ms
I (47799) Anzeige: fertig nach 599 ms
I (49000) Anzeige: fertig nach 599 ms
I (50201) Anzeige: fertig nach 599 ms
I (50801) Anzeige: Refresh 62 bei 26.42 °C
I (51402) Anzeige: fertig nach 599 ms
I (52003) Anzeige: Refresh 63 bei 26.37 °C
I (53856) Anzeige: fertig nach 1852 ms
I (54457) Anzeige: Refresh 64 bei 26.36 °C
I (55057) Anzeige: fertig nach 599 ms
```

## Aufnahme mit dem neuen Panel (25.12.2026, Commit `68ab14b`)

Mit Prüfquelle „Zähler“ (kein Ton) über die Konsole, ohne Akku und ohne Zusatzplatine. Nummern in Klammern: `aufnahme-sicher.md` und `zusatzplatine-rev-k.md` (Z).

| Prüfung | Ergebnis |
|---|---|
| Aufnahme 14,7 s mit zwei Teil-Refreshs währenddessen | Kopf ok, Sprünge 0, längster Schreibvorgang 64 ms, kein `Puffer voll` |
| Marker während der Aufnahme | Bildschirm zählt `markers: 1`, Teil-Refresh 600 ms |
| `test aufnahme aus` während der Aufnahme (E4) | `Aufnahme läuft, die LED bleibt an`, keine Zeile `LED aus` |
| Reset nach mehr als 15 s Aufnahme (A1) | `1 abgebrochene Aufnahmen fertiggestellt`; gerettet 15,0 s, Kopf und RIFF-Länge ok, `dauer_ms` 15024 passt, Sprünge 0 (am PC geprüft) |
| Aufnahme direkt danach | 4,4 s, Kopf ok, Sprünge 0 |
| Start ohne Zusatzplatine (Z A1), `haptik kalibrieren` (Z A4) | `keine (0x5A antwortet nicht)`, `Einschalter Button`, `VBUS=-`; `keine Zusatzplatine`, Gerät läuft weiter |

Beobachtet: Die microSD wurde nach dem Umbau zweimal nicht erkannt (`send_op_cond 0x107`), nach erneutem Einstecken bei drei Starts in Folge schon. Ohne Akku misst GPIO4 am USB rund 4,16 V und die Anzeige steht auf 95 %; vermutlich ist das die Ausgangsspannung des Laders.

## Netz und Web-Ansicht (25.12.2026, gleiche Firmware)

Netz „Apfel“ auf Platz 1, PC im selben Netz, Web-Ansicht über den Konsolenbefehl `web`. Nummern: `aufnahme-sicher.md`.

| Prüfung | Ergebnis |
|---|---|
| Verbindung und Uhr | verbunden, danach `Zeit: per SNTP gestellt`, `Uhr gestellt: true` |
| `cerebro.local` | löst auf 172.20.10.6 auf |
| `GET /`, `/api/aufgaben` ohne Anmeldung | 200, 401 |
| Falsche, richtige PIN | 401, 200 |
| Aufgaben, Termine, Suche, Aufnahmen | je 200 |
| Ungültige Kennung | 404 |
| Gerettete Aufnahme (A4) | steht mit Dauer in der Liste, Ton lässt sich vollständig laden; Abspielen im Browser nicht geprüft |
