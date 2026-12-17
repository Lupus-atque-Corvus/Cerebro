# F4: Anzeige-Task und Statusseite, Prüfprotokoll

Stand 17.12.2026. Firmware v0.1.0, ESP-IDF v5.5.5, Board ESP32-S3-ePaper-1.54G (COM3), Panel GDEM0154F61H.

## Umfang

- `cerebro-epd`: `GPanel` implementiert den Anzeige-Trait aus `cerebro-core`. `pack_framebuffer` wandelt den 1-Bit-Puffer ins Panelformat (00 Schwarz, 01 Weiß).
- Modus: erster Refresh voll, danach bis zu 5 schnelle, dann wieder voll (Entscheidung Traum 17.12.2026). Schnell nur bei 15 bis 35 °C laut SHTC3, ohne Temperatur voll, außerhalb von 0 bis 40 °C kein Refresh.
- Firmware: Anzeige-Task (`anzeige.rs`) mit `RefreshPlanner` (180 s im Ruhezustand, 24 h Auffrischen, Zähler in NVS), Statusseite (Info-Bildschirm), BOOT als Ersatz-REC zeichnet neu als „Bedienung“.
- Hardware-Zugriff gemeinsam mit der Messreihe in `epd_hw.rs`.

## Prüfungen

| Prüfung | Ergebnis |
|---|---|
| Statusseite erscheint | ja: Version, freier Speicher, „keine IP“, „kein Host“; Texte und Umlaute lesbar, schwarz auf weiß; WLAN-Symbol durchgestrichen (gewollt, kein WLAN) |
| Erster Refresh nach dem Start | voll, 20,93 s, 26,2 °C |
| 180-s-Regel über einen Reset | Nach dem Flashen wartete der Task 89 s (letzter Refresh 91 s vorher), dann Refresh 24 |
| Bedienung (BOOT) ohne 180-s-Grenze | schneller Refresh 12,76 s, 27,2 °C, Bild sauber, kein Geisterbild |
| Zähler in NVS | 22 vor dem Test, 25 danach |
| Stapel | 16 KB für den Task und 8 KB im Haupttask reichten nicht (Stapelüberlauf, Neustartschleife ohne Zugriff aufs Panel); Task nun 48 KB, Zeichnen im Task |

## Abweichung von der Spezifikation

Der Planer kennt nach einem Reset nicht, was auf dem Display steht, und zeichnet deshalb immer zuerst voll. Die 180-s-Grenze gilt über den Reset durch einen Zeitstempel im RTC-Speicher (Systemzeit, übersteht Software-Resets; nach Spannungsverlust entfällt die Sperre).

## Nicht erledigt in F4

- Bild aus Datei (braucht die microSD, F3).
- Drehung als Einstellung (der Puffer unterstützt sie, es gibt noch keine gespeicherte Einstellung).
- Akku in der Kopfzeile (Umrechnung mV in Prozent fehlt, F8), „Stand“ ohne RTC (F3).

## Log-Auszug vom Board

```
[f4] I (3595) Vorheriger Lauf: begann mit Reset Panik, lief mindestens 3 s
[f4] I (3605) Anzeige: bisher 22 Refreshs in NVS
[f4] I (3607) Pegel BOOT GPIO0: HIGH (Start)
[f4] I (3661) Anzeige: Refresh 23 bei 26.20 °C
[f4] I (24592) Anzeige: fertig nach 20930 ms
[f4b] I (3595) Vorheriger Lauf: begann mit Reset USB, lief mindestens 107 s
[f4b] I (3605) Anzeige: bisher 23 Refreshs in NVS
[f4b] W (3606) Anzeige: letzter Refresh vor dem Reset, erstes Bild in 89 s
[f4b] I (3607) Pegel BOOT GPIO0: HIGH (Start)
[f4b] I (123666) Anzeige: Refresh 24 bei 25.98 °C
[f4b] I (144598) Anzeige: fertig nach 20931 ms
[f4b] I (340425) Pegel BOOT GPIO0: HIGH -> LOW bei 336817 ms, vorher 336817 ms gehalten, Wechsel 1
[f4b] I (340480) Anzeige: Refresh 25 bei 27.18 °C
[f4b] I (340571) Pegel BOOT GPIO0: LOW -> HIGH bei 336963 ms, vorher 146 ms gehalten, Wechsel 2
[f4b] I (353236) Anzeige: fertig nach 12755 ms
```
