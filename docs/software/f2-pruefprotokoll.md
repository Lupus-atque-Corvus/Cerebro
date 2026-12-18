# F2: Rückmeldung (Haptik, LED, Ton), Prüfprotokoll

Stand 18.12.2026, Board Waveshare ESP32-S3-ePaper-1.54G ohne Zusatzelektronik (Rev H nicht gebaut).

## Umfang

- `cerebro_core::feedback`: Muster aus Spezifikation 3.3 als Schrittfolgen (`Cue`, `Step`, `Player`, `LedBase`), 11 Tests.
- Firmware `rueckmeldung.rs`: LED auf GPIO43 (aktiv LOW), Motor über LEDC-PWM (5 kHz) auf GPIO44, Muster aus der Hauptschleife, Klick (20 ms) bei jeder Taste außerhalb einer Aufnahme.
- Konsole: `muster start|marker|gespeichert|frage|fehler|akku|klick`, Prüfhilfen `test aufnahme an|aus`, `test warten an|aus`.

## Regeln und ihre Prüfung

| Regel | Umsetzung | Prüfung |
|---|---|---|
| Motor nie während einer Aufnahme | `quiet` im Spieler und zusätzlich `motor_on = motor && !recording` in der Firmware | Unit-Tests (`quiet_blocks_motor_and_tone_but_not_led`), Log unten |
| LED an während jeder Aufnahme | Grundzustand `On`; Muster dürfen nur kurz unterbrechen (Marker, Fehler) | Unit-Test, Log |
| Startpuls 80 ms, danach 150 ms Abstand | Muster `RecordingStart` = 230 ms; die Aufnahme beginnt erst nach `pattern_len_ms` (F3) | Unit-Test |
| Marker ohne Motor und Ton | Muster enthält keinen Motor | Unit-Test |

## Log-Auszug vom Board (Konsolenbefehle, Zeiten in ms der Firmware)

```
muster start:    Motor an, LED an (3147) -> Motor aus, LED an (3228, 81 ms) -> LED aus (3378, 150 ms später); Ton Start
muster fehler:   Motor an (7198) -> Motor aus (7599, 401 ms); LED 3 mal an/aus im Abstand von 100 ms; Ton Error
test aufnahme an: LED an (10161), Motor bleibt aus
muster klick:    in der Aufnahme keine Ausgabe (kein Motor)
muster fehler:   in der Aufnahme: Motor bleibt aus, LED blinkt 3 mal und kehrt auf an zurück
muster marker:   in der Aufnahme: LED aus, an, aus, an (80 ms-Schritte), Motor aus
test aufnahme aus: LED aus
muster gespeichert: Motor 2 mal 60 ms, LED aus
muster akku:     Motor 3 mal 60 ms
```

## Nicht geprüft

- Der Motor und die Status-LED sind am unmodifizierten Board nicht bestückt; geprüft sind die Befehle an die Treiber (Log der gesetzten Zustände), nicht Vibration, Leuchten oder Spannung am Gate. Das folgt mit dem Rev-H-Umbau.
- Töne: Der Codec (ES8311) ist noch nicht angebunden; Töne erscheinen nur im Log. Der Klick läuft als Vibration; eine Auswahl Klickton oder Vibration kommt mit dem Audio-Treiber.
- Wie bei F3 vorgesehen, startet eine echte Aufnahme erst nach dem Startmuster.
