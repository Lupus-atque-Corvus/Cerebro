# F7: Plugins aus dem Manifest, Prüfprotokoll

Stand 18.12.2026, G-Board, microSD.

## Umfang

- `plugins.rs` liest `/cerebro/manifest.json` beim Start, nach jedem Manifest-Abruf (F5) und per Konsole `manifest <json>` (Einrichtung ohne WLAN, Inhalt wird vorher geprüft).
- Das Menü zeigt die Plugins vor den Systemeinträgen. REC wählt ein Plugin und startet eine einmalige Aufnahme damit.
- Die Plugin-ID steht in den Metadaten (`"plugin"`). Mit `max_dauer_s` endet die Aufnahme nach der Höchstdauer.

## Am Board

```
### manifest {"version":1,"standard":"auto","plugins":[{"id":"auto","name":"Auto"},{"id":"einkauf","name":"Einkauf","max_dauer_s":8}]}
plugins: Manifest Version 1: 2 Plugins, Standard auto
Geste Down Short: Bildschirm Menu { selected: 0 } ...
Geste Down Short: Bildschirm Menu { selected: 1 } ...
Geste Rec Short: Bildschirm Menu { selected: 1 } ... Aktion Some(StartRecording { plugin: 1, once: true })
Aufnahme gestartet (Plugin einkauf, Prüfquelle)
Aufnahme: Höchstdauer des Plugins erreicht
Aufnahme gespeichert: 20261218-111724-a99d ... (7989 ms, ...)
Aufnahme prüfen: ... 128219 Proben = 8013 ms, Sprünge im Zähler: 0
Metadaten: { "id": "20261218-111724-a99d", ..., "plugin": "einkauf", ... "sync": "wartet" }
```

Befund: Fertig-Kriterium „Plugin wählen, aufnehmen, Plugin-ID steht in den Metadaten“ erfüllt.

## Offen

- Ansagen (`ansage`) abspielen: braucht den ES8311-Treiber.
- Menübild mit Plugin-Namen am Panel nicht fotografiert; gezeichnet wird es vom bestehenden Menü-Renderer (Tests in `cerebro-core`).
