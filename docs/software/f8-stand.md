# F8: Energie, Stand 18.12.2026 (ungetestet am Board)

Umgesetzt, aber noch nicht am Board ausprobiert:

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
