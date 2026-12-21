# F8: Energie, Stand 18.12.2026

Umgesetzt:

- **Herunterfahren** (`energie::power_off`): Motor-Gate LOW ohne Pull-up und LED aus werden gehalten, GPIO17 wird freigegeben. Im Akkubetrieb ist das Board danach aus. Hängt es an USB, geht es in den Deep-Sleep und wacht mit PWR (GPIO18, ext0) wieder auf; das ist ein Neustart.
- Auslöser: Einschalter (`taster`: PWR 2 s halten; `schieber`: 200 ms losgelassen) und Akku leer.
- Vorher wird eine laufende Aufnahme gespeichert und ein laufender Refresh abgewartet (höchstens 30 s), damit das Panel nicht mitten im Bildaufbau stromlos wird.
- **Akkuwächter** (`cerebro_core::battery::BatteryGuard`, 3 Tests): warnt einmal unter 15 % (Muster `akku`, 3 × 60 ms), erneut erst nach Laden über 20 %; fährt herunter, wenn drei Messungen in Folge (alle 10 s) unter 3300 mV liegen. Ohne Akku (Pin schwebt) kein Alarm.

Noch nicht umgesetzt:

- Ruhezustand mit Deep-Sleep nach Untätigkeit und Wecken über HOCH, RUNTER, REC, BOOT und die Uhr (Spezifikation 9).
- Ruhestrommessung (Fertig-Kriterium F8) und Kalibrierung der Entladekurve und der 3300-mV-Schwelle.

Prüfung am Board (wenn es wieder angeschlossen ist):

1. Mit Akku und ohne USB: PWR 2 s halten, Board geht aus. Mit PWR wieder einschalten.
2. An USB: PWR 2 s halten. Das Log meldet „noch Strom (USB), Deep-Sleep bis PWR“, der COM-Port verschwindet. PWR kurz drücken: Neustart.
3. Während einer Aufnahme PWR 2 s halten: Die Aufnahme liegt danach vollständig auf der Karte (`pruefe` nach dem Neustart zeigt sie nicht mehr; Karte am PC prüfen).

## Prüfung am Board (USB, 18.12.2026)

Konsole `test aus` (wie PWR 2 s halten, dazu Wecken nach 15 s) während einer laufenden Aufnahme:

```
Aufnahme gestartet (Plugin 0, Prüfquelle)
### gesendet: test aus
Aufnahme gespeichert: 20261218-110738-fac6 ... (9800 ms, 314582 Byte Ton, ...)
W (37628) energie: Herunterfahren: Konsole (Prüfung)
W (38628) energie: Herunterfahren: noch Strom (USB), Deep-Sleep bis PWR
(COM-Port weg, nach 15 s wieder da)
Vorheriger Lauf: begann mit Reset Deep-Sleep, lief mindestens 26 s
Anzeige: letzter Refresh vor dem Reset, erstes Bild in 133 s
```

Befund: Die Aufnahme wird vor dem Herunterfahren gespeichert; ein laufender Refresh wird abgewartet (7 s zwischen Speichern und Herunterfahren); das Board geht an USB in den Deep-Sleep und wacht wieder auf. Die 180-s-Regel gilt auch nach dem Wecken.

Nicht geprüft: Abschalten im Akkubetrieb (braucht Akku und Hand an PWR), Wecken über PWR, Akkuwarnung und Abschalten bei leerem Akku (keine Entladung gemacht).
