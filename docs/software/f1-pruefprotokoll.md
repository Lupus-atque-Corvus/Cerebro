# F1: Prüfprotokoll Gestenerkennung und Zustandsautomat

Stand 17.12.2026 (nachts, ohne Nutzer am Board). Firmware v0.1.0, Board ESP32-S3-ePaper-1.54G (COM3).

## Umfang

- `cerebro_core::ui::gestures`: Entprellung (30 ms), kurz, lang, doppelt, Push-to-talk-Ereignis, Konsolenzeilen. Zeiten als Konstanten, 13 Tests.
- `cerebro_core::power`: Einschaltlogik `taster` und `schieber` (Entscheidung, noch ohne Herunterfahren), 5 Tests.
- Firmware: Tasten HOCH, RUNTER, REC und BOOT (als REC) gehen durch die Erkennung in den Zustandsautomaten `Ui`; Konsole über USB-Serial-JTAG (`konsole.rs`); Einstellungen Drehung, Einschalter und Ansagen in NVS; Anzeige zeichnet den Bildschirm der Oberfläche; die Uhr liefert das Datum für den Start-Bildschirm.
- Aktionen ohne Umsetzung (Aufnahme, Briefing, Sync, WLAN) stehen im Log als „noch nicht umgesetzt“.

## Geprüft

| Prüfung | Ergebnis |
|---|---|
| `cargo test --workspace` | grün |
| Konsole: `hoch`, `hoch doppelt`, `hoch lang`, `rec lang` im Start-Bildschirm | Aktionen PlayBriefing(Day), PlayBriefing(Week), Sync, keine; Rückmeldung Click |
| Konsole: `runter` öffnet das Menü, weiteres `runter` blättert, `rec` öffnet Einstellungen | Bildschirme wie in Spezifikation 3.2 |
| Einstellung „Ansagen“ zweimal umgeschaltet | Aktion ToggleAnnouncements je Druck, Wert in NVS |
| Menü schließt nach 30 s ohne Eingabe | Rückkehr zum Start, Refresh ohne 180-s-Wartezeit (aktive Bedienung) |
| Konsole: `bild` | Bild von der SD und zurück, schnelle Refreshs mit 12,77 s |
| Unbekannte Zeilen (`blah`, `rec lang extra`) | Warnung, keine Wirkung |
| Zeile über 64 Zeichen mit `hoch lang` am Ende | Warnung, auch der Rest der Zeile verfällt |
| Taste während das SD-Bild steht | verlässt nur das Bild, die Geste verfällt (keine unsichtbare Umstellung) |
| Mehrere Eingaben während eines Refreshs | werden zusammengefasst, es zählt der neueste Stand |

## Zwei-Tasten-Betrieb am unmodifizierten Board

BOOT ist REC. PWR (GPIO18, am Board fest verlötet) ist im Modus `taster` zugleich RUNTER; PWR zählt erst nach dem ersten Loslassen, damit das Halten zum Einschalten nichts auslöst. HOCH gibt es nur per Konsole. Die Zuordnung ist in `logical_buttons` getestet (Tests grün); der echte Druck auf PWR ist nicht geprüft.

## Echter Tastendruck (18.12.2026, unmodifiziertes Board)

BOOT (REC) und PWR (RUNTER) von Hand gedrückt, Log vom Board:

```
Pegel BOOT GPIO0: HIGH -> LOW ... LOW -> HIGH, 100 ms gehalten   -> Geste Rec Short
Pegel BOOT GPIO0: ... 3804 ms gehalten                            -> Geste Rec Long (bei 600 ms, schon beim Halten), danach "lang gehalten, losgelassen"
Pegel BOOT GPIO0: 100 ms und 110 ms gehalten, zwei Mal           -> Geste Rec Short, Geste Rec Short (REC kennt kein doppelt)
Pegel PWR GPIO18: HIGH -> LOW ... LOW -> HIGH, 200 ms gehalten   -> Geste Down Short: Bildschirm Menu { selected: 0 }
```

Befund: Jeder Druck erzeugt genau zwei Flanken, kein Prellen im Log. PWR als RUNTER öffnet das Menü. Der Pegelablauf stammt aus den Pegelmeldungen der Firmware, nicht aus einer Messung am Oszilloskop; Prellen unter 30 ms wird ohnehin entprellt.

## Nicht geprüft (braucht Hand am Board)

- HOCH, RUNTER und REC sind am unmodifizierten Board nicht eingelötet; die doppelte Geste (nur HOCH) ist nur mit simulierten Pegeln getestet.
- PWR als Schieber: Flackern von 130 bis 240 ms beim Drücken (F0-Befund) gegen die 200-ms-Schwelle von `schieber`. Die Schwelle steht in `power.rs`; geprüft wird mit dem Rev-H-Schieber.
- Die Rückmeldung (Klick, Vibration) folgt mit F2; bis dahin nur im Log.

## Log-Auszug (Konsole, 17.12.2026)

```
[54805 ms] Anzeige: Refresh 53 bei 24.88 °C
[75279 ms] Geste Up Short: Bildschirm Start, Rückmeldung Some(Click), Aktion Some(PlayBriefing(Day))
[75280 ms] WARNUNG Aktion PlayBriefing(Day) ist noch nicht umgesetzt (F2 bis F7)
[77286 ms] Geste Up Double: Bildschirm Start, Rückmeldung Some(Click), Aktion Some(PlayBriefing(Week))
[77288 ms] WARNUNG Aktion PlayBriefing(Week) ist noch nicht umgesetzt (F2 bis F7)
[79253 ms] Geste Up Long: Bildschirm Start, Rückmeldung Some(Click), Aktion Some(Sync)
[79254 ms] WARNUNG Aktion Sync ist noch nicht umgesetzt (F2 bis F7)
[81239 ms] Geste Rec Long: Bildschirm Start, Rückmeldung Some(Click), Aktion None
[83204 ms] Geste Down Short: Bildschirm Menu { selected: 0 }, Rückmeldung Some(Click), Aktion None
[83266 ms] Anzeige: Refresh 54 bei 24.84 °C
[84201 ms] Geste Down Short: Bildschirm Menu { selected: 1 }, Rückmeldung Some(Click), Aktion None
[85193 ms] Geste Down Short: Bildschirm Menu { selected: 2 }, Rückmeldung Some(Click), Aktion None
[86294 ms] Geste Down Short: Bildschirm Menu { selected: 3 }, Rückmeldung Some(Click), Aktion None
[88276 ms] Geste Rec Short: Bildschirm Settings { selected: 0 }, Rückmeldung Some(Click), Aktion None
[89258 ms] Geste Down Short: Bildschirm Settings { selected: 1 }, Rückmeldung Some(Click), Aktion None
[90239 ms] Geste Down Short: Bildschirm Settings { selected: 2 }, Rückmeldung Some(Click), Aktion None
[92221 ms] Geste Rec Short: Bildschirm Settings { selected: 2 }, Rückmeldung Some(Click), Aktion Some(ToggleAnnouncements)
[94296 ms] Geste Rec Short: Bildschirm Settings { selected: 2 }, Rückmeldung Some(Click), Aktion Some(ToggleAnnouncements)
[96128 ms] Anzeige: Refresh 55 bei 24.81 °C
[96240 ms] Geste Down Short: Bildschirm Settings { selected: 3 }, Rückmeldung Some(Click), Aktion None
[108953 ms] Anzeige: Refresh 56 bei 24.81 °C
[129951 ms] Anzeige: Refresh 57 bei 24.81 °C
```

```
### gesendet bei 5042 ms: bild
[167671 ms] Anzeige: Refresh 58 bei 24.71 °C
[180439 ms] Anzeige: fertig nach 12766 ms
### gesendet bei 30072 ms: bild
[192650 ms] Anzeige: Refresh 59 bei 24.71 °C
[205418 ms] Anzeige: fertig nach 12766 ms
### gesendet bei 55054 ms: blah
[217582 ms] Konsole: unbekannter Befehl "blah"
### gesendet bei 57032 ms: rec lang extra
[219563 ms] Konsole: unbekannter Befehl "rec lang extra"
```
