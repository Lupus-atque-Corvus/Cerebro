# F5: WLAN, Upload, Manifest, Stand 18.12.2026

## Umgesetzt

- `netz.rs`: eigener Thread. Wacht nach jeder gespeicherten Aufnahme, beim Start und alle 15 min auf. Ohne Host- oder WLAN-Daten tut er nichts außer einer Logzeile.
- Bis zu fünf Netze in NVS (`wlan1_ssid` … `wlan5_pass`), der Reihe nach versucht. Eingabe über die Konsole: `wlan <1-5> <ssid>|<passwort>`, `wlan <1-5> -` löscht. Host: `host <url> <token>`. Werte erscheinen nie im Log.
- Upload aller Aufnahmen mit `"sync": "wartet"`: erst `PUT …/meta`, dann `PUT …/audio` in 4-KB-Blöcken mit Content-Length. Nach `201` steht in den Metadaten `"sync": "bestaetigt"`. Während einer Aufnahme wird nicht gesendet; eine laufende Übertragung bricht nach der aktuellen Datei ab.
- `GET /v1/manifest`, gültiges Manifest nach `/cerebro/manifest.json` (F7 liest es).
- WLAN nur für den Abgleich an, danach `disconnect` und `stop` (Spezifikation 9).
- Kopfzeile: Zahl wartender Aufnahmen. Kein WLAN-Symbol: Das WLAN ist nur Sekunden an, ein Symbol kostete je zwei Refreshs (shortcut im Code).
- Eigene Partitionstabelle (`partitions.csv`): WLAN und HTTP brauchen mehr als 1 MB. NVS bleibt an 0x9000 (Einstellungen und Refreshzähler bleiben erhalten), zwei App-Partitionen zu 3,75 MB für F9, dazu `coredump` für die Fehlersuche. Beim ersten Flashen nach dem Wechsel `--erase-parts otadata` angeben.

## Am Board geprüft

```
Netz: kein Host eingerichtet (Konsole: host <url> <token>)
### gesendet: wlan 1 TestNetz|geheimespasswort
Konsole: WLAN 1 gespeichert
### gesendet: wlan 1 -
Konsole: WLAN 1 gelöscht
```

Das Passwort erscheint nicht im Log. Die Firmware mit WLAN-Treiber lief den 10-Minuten-Aufnahmetest lückenlos (F3-Protokoll).

## Offen

- Echter Upload und Manifest-Abruf: Dafür trägst du deine WLAN-Daten und den Host selbst ein, nicht über den Chat. So geht's:
  1. Board per USB anstecken, `espflash monitor` öffnen und eintippen: `wlan 1 <Netzname>|<Passwort>`.
  2. Auf dem PC den Host starten mit `CEREBRO_ADDR=0.0.0.0:8484` und eigenem `CEREBRO_TOKEN`.
  3. Am Board eintippen: `host http://<IP des PCs>:8484 <Token>`.
- Einrichtungsportal (Access Point mit Webseite) statt Konsole.
- Uhrzeit vom Host oder per SNTP stellen.
- `POST /v1/device/status`.
