# Prüfprotokoll: Zusatzplatine Rev K

Stand: 22.12.2026. **Am Board noch nicht ausgeführt.** Die Platine ist nicht gebaut. Am PC getestet sind nur die Registerfolgen gegen einen simulierten Chip (`cerebro_core::haptics`) und das Verwerfen des Weckimpulses (`cerebro_core::dock`). Ergebnisfelder leer lassen, bis die Prüfung gelaufen ist.

| | |
|---|---|
| Datum | |
| Board, Zusatzplatine | |
| Commit | |
| Oszilloskop oder Messgerät | |

**Erst diese Firmware flashen, dann die Zusatzplatine anstecken.** Firmware bis 0.2.0 treibt GPIO43 gegen den Spannungsteiler und lässt die LED dauernd leuchten.

## A. Ohne Zusatzplatine

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| A1 | Start am USB, Log lesen | `Zusatzplatine: keine (0x5A antwortet nicht)`, `Einschalter Button` (ohne gespeicherte Wahl), in der 10-s-Zeile `VBUS=-` | |
| A2 | BOOT kurz, noch einmal kurz | Aufnahme startet und wird gespeichert | |
| A3 | PWR kurz, danach PWR 2 s halten | Menü öffnet; danach fährt das Gerät herunter | |
| A4 | `haptik kalibrieren` | `keine Zusatzplatine`, das Gerät läuft weiter | |
| A5 | GPIO43 und GPIO44 (J1 Pin 11 und 12) beim Einschalten messen | GPIO43 nach dem Bootlog des ROM nicht mehr getrieben; GPIO44 durchgehend HIGH | |

## B. Mit Zusatzplatine: Start und LED

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| B1 | Schieber EIN, Start, Log lesen | `Zusatzplatine: erkannt (DRV2605L an 0x5A)`, `Einschalter Slider` | |
| B2 | LED beim Einschalten und bei fünf Resets beobachten | bleibt aus, kein Flackern | |
| B3 | VBUS im Akkubetrieb beim Reset messen | höchstens 0,30 V (gerechnet) | |
| B4 | HOCH, RUNTER, REC je kurz und lang | je eine passende Zeile `Geste` im Log | |
| B5 | Aufnahme von 60 s mit Blick auf die LED | leuchtet ab dem Startmuster ohne Lücke bis zum Speichern | |
| B6 | während einer Aufnahme `test aufnahme aus`, `test warten an`, `test warten aus`, Menütasten | LED bleibt an | |
| B7 | während einer Aufnahme Marker setzen (HOCH kurz), dann `muster fehler` und `muster marker` | LED bleibt ohne Unterbrechung an | |
| B8 | Schieber AUS im Akkubetrieb, dann mit USB | Gerät aus beziehungsweise Deep-Sleep; LED aus, Motor aus | |
| B9 | nach B8 mit USB: Schieber EIN | Neustart, kein sofortiges Wiedereinschlafen | |
| B10 | Schieber EIN, Akkubetrieb (Labornetzteil statt Zelle, 3,2 V): Abschalten bei leerem Akku abwarten, 5 min beobachten, Strom messen; danach RUNTER, dann ins Dock | `Deep-Sleep bis Down (GPIO2)`, kein Neustart von selbst; RUNTER und Dock starten das Gerät | |

## C. Vibration

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| C1 | erster Start | `Haptik: nicht kalibriert`, keine Vibration beim Start | |
| C2 | Motor im Gehäuse, `haptik kalibrieren` | rund 0,5 bis 0,7 s Vibration, dann `kalibriert und gespeichert`; Werte notieren | |
| C3 | Neustart | `Haptik: Kalibrierung ...` mit den Werten aus C2, keine Vibration | |
| C4 | `muster klick`, `gespeichert`, `akku`, `fehler`, `start` | 20 ms, 2 × 60 ms, 3 × 60 ms, 400 ms, 80 ms; Pulse einzeln spürbar. Reichen 20 ms beim Klick? Der Motor braucht bis zu 40 ms auf halbe Stärke (Datenblatt) | |
| C5 | Spannung am Motor bei `muster fehler` messen | im Dauerlauf 1,8 V eff., Spitze höchstens 2,62 V | |
| C6 | Strom des DRV2605L rund 1 s nach einem Muster | Standby, höchstens 7 µA (Datenblatt) | |
| C7 | während einer Aufnahme `muster fehler`, `muster klick`, `haptik kalibrieren` | keine Vibration, `Aufnahme läuft` | |
| C8 | fünf Aufnahmen, die ersten 0,5 s anhören | kein Nachschwingen des Startpulses | |
| C9 | Motor abklemmen, `haptik kalibrieren` | `Kalibrierung gescheitert, alte Werte gelten` | |

## D. VBUS und Weckimpuls

| Nr. | Schritte | Erwartet | Ergebnis |
|---|---|---|---|
| D1 | im Akkubetrieb ins Dock stellen und herausnehmen | `VBUS: da (Dock oder USB)` und `VBUS: weg`; 10-s-Zeile `VBUS=HIGH` und `LOW` | |
| D2 | Pegel an GPIO43 mit Strom messen | rund 3,2 V bei 5,0 V, nie über 3,6 V | |
| D3 | Weckimpuls an GPIO2 mit dem Oszilloskop messen: Dauer und Abstand zur Flanke an GPIO43 | 120 bis 200 ms LOW, Abstand unter 30 ms. Weicht es ab, `PULSE_MAX_MS` in `dock.rs` anpassen | |
| D4 | 20-mal ins Dock stellen, dabei auch schräg und wackelnd | im Log `Pegel RUNTER ... LOW`, aber keine `Geste Down`; Bildschirm bleibt | |
| D5 | während einer Aufnahme ins Dock stellen | Aufnahme läuft weiter, keine Pause; `pruefe` ohne Lücke (`test quelle zaehler`) | |
| D6 | im Dock RUNTER kurz drücken, eine Sekunde nach dem Einsetzen | Menü öffnet | |
| D7 | D1 bis D4 mit USB-Kabel statt Dock | gleich | |

## Log-Auszug

(leer, nach der Prüfung einfügen)
