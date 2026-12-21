# F4: Anzeige-Task und Statusseite, Prüfprotokoll

Stand 17.12.2026. Firmware v0.1.0, ESP-IDF v5.5.5, Board ESP32-S3-ePaper-1.54G (COM3), Panel GDEM0154F61H.

## Umfang

- `cerebro-epd`: `GPanel` implementiert den Anzeige-Trait aus `cerebro-core`. `pack_framebuffer` wandelt den 1-Bit-Puffer ins Panelformat (00 Schwarz, 01 Weiß).
- Modus: erster Refresh voll, danach bis zu 5 schnelle, dann wieder voll (Entscheidung Traum 17.12.2026). Schnell nur bei 15 bis 35 °C laut SHTC3, ohne Temperatur voll, außerhalb von 0 bis 40 °C kein Refresh.
- Firmware: Anzeige-Task (`anzeige.rs`) mit `RefreshPlanner` (180 s im Ruhezustand, 24 h Auffrischen, Zähler in NVS), Statusseite (Info-Bildschirm), BOOT als Ersatz-REC zeichnet neu als „Bedienung“.
- Hardware-Zugriff gemeinsam mit der Messreihe in `epd_hw.rs`.
- Bild aus Datei von der microSD (`sd.rs`, `Framebuffer::from_pbm`), Drehung in NVS, Akku-Prozent in der Kopfzeile.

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

## Weitere Prüfungen (nach dem ersten Protokoll)

| Prüfung | Ergebnis |
|---|---|
| microSD 1 Bit mit FAT über VFS (`/sdcard`) | Karte wird eingehängt, `bild.pbm` (PBM P4, 200 × 200) gelesen |
| Bild aus Datei (BOOT kurz) | Bild erscheint richtig herum: Quadrat links oben gefüllt, rechts unten leer, X und Rahmen. Schneller Refresh 12,75 s |
| Drehung (BOOT lang, ab 2 s) | Bild dreht sich um 180°, Wert in NVS; nach einem Neustart meldet das Log „Einstellung Drehung: 180°“ |
| 5 schnelle Refreshs in Folge (Refresh 29 bis 33) | je 12,74 bis 12,75 s, sauber, keine Geisterbilder |
| Refresh 34 danach | Voll-Refresh, 20,92 s, sauber |
| Zusammenfassen von Aufträgen | Vier Drücke innerhalb von 1,5 s lösten zwei Refreshs aus (erster sofort, die drei übrigen zusammengefasst) |
| Akku in der Kopfzeile | **Berichtigung 18.12.2026:** In F4 stand der Wert nur im Log, die Statusseite bekam ihn nicht (`battery_percent: None`); die Angabe „95 % angezeigt“ war falsch. Behoben in `fw/akku-uhr`, siehe unten |

## Nicht in F4

- Drehung als Menü-Einstellung: seit F1 über Menü, Einstellungen (siehe `f1-pruefprotokoll.md`); BOOT ist dort REC.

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

Auszug zweiter Lauf (SD, Drehung, schnelle Refreshs):

```
[3726 ms] Einstellung Drehung: aus
[3730 ms] Pegel BOOT GPIO0: HIGH (Start)
[3784 ms] Anzeige: Refresh 28 bei 27.78 °C
[24706 ms] Anzeige: fertig nach 20921 ms
[48258 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 44527 ms, vorher 44527 ms gehalten, Wechsel 1
[48468 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 44737 ms, vorher 210 ms gehalten, Wechsel 2
[48538 ms] Anzeige: Refresh 29 bei 27.94 °C
[61291 ms] Anzeige: fertig nach 12752 ms
[151917 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 148186 ms, vorher 103449 ms gehalten, Wechsel 3
[155038 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 151307 ms, vorher 3121 ms gehalten, Wechsel 4
[155094 ms] Anzeige: Refresh 30 bei 29.02 °C
[167841 ms] Anzeige: fertig nach 12746 ms
[214175 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 210444 ms, vorher 59137 ms gehalten, Wechsel 5
[214335 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 210604 ms, vorher 160 ms gehalten, Wechsel 6
[214389 ms] Anzeige: Refresh 31 bei 29.13 °C
[214600 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 210869 ms, vorher 265 ms gehalten, Wechsel 7
[214751 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 211020 ms, vorher 151 ms gehalten, Wechsel 8
[215042 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 211311 ms, vorher 291 ms gehalten, Wechsel 9
[215192 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 211461 ms, vorher 150 ms gehalten, Wechsel 10
[215482 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 211751 ms, vorher 290 ms gehalten, Wechsel 11
[215612 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 211881 ms, vorher 130 ms gehalten, Wechsel 12
[227138 ms] Anzeige: fertig nach 12748 ms
[227194 ms] Anzeige: Refresh 32 bei 29.20 °C
[239940 ms] Anzeige: fertig nach 12745 ms
[245909 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 242178 ms, vorher 30297 ms gehalten, Wechsel 13
[246059 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 242328 ms, vorher 150 ms gehalten, Wechsel 14
[246113 ms] Anzeige: Refresh 33 bei 29.11 °C
[258858 ms] Anzeige: fertig nach 12744 ms
[367242 ms] Pegel BOOT GPIO0: HIGH -> LOW bei 363511 ms, vorher 121183 ms gehalten, Wechsel 15
[367432 ms] Pegel BOOT GPIO0: LOW -> HIGH bei 363701 ms, vorher 190 ms gehalten, Wechsel 16
[367497 ms] Anzeige: Refresh 34 bei 28.89 °C
[388418 ms] Anzeige: fertig nach 20920 ms
```

## Nachtrag 18.12.2026 (Branch `fw/akku-uhr`)

| Prüfung | Ergebnis |
|---|---|
| Akku-Prozent in der Kopfzeile | angezeigt, 85 % bei 4084 mV (Sichtprüfung) |
| „Stand HH:MM“ in der Kopfzeile | angezeigt, Uhrzeit stimmt (Sichtprüfung); Stand = Zeit des letzten Refreshs mit geändertem Inhalt, keine laufende Uhr |
| Akku-Sprung beim Kaltstart (3882 mV einmalig, sonst 4070 bis 4160) | nicht reproduzierbar: Kaltstart mit 30 Messungen im Sekundentakt blieb bei 4156 bis 4162 mV; warme Starts ±2 mV. Der Einzelwert trat direkt nach dem Einlegen der SD-Karte und dem Einschalten auf, Ursache offen |
| Uhr PCF85063 | Control_1 las nach dem Einschalten `0x80` (EXT_TEST gesetzt): die Uhr stand still (zwei Resets im Abstand von 34 s lasen dieselbe Zeit). Die Firmware löscht EXT_TEST und STOP beim Start; danach läuft die Uhr mit der PC-Uhr |
| Uhr stellen | Bis der Host-Sync (F5) stellt, setzt die Firmware die Uhr auf den Bauzeitpunkt (MEZ/MESZ), wenn sie ungültig ist oder davor steht; sie geht dadurch um die Zeit zwischen Bauen und Flashen nach (rund 30 s) |
| Drehung zurückgestellt | BOOT 4,6 s gehalten: Drehung aus, Anzeige normal |

Log-Auszug Nachtrag (Uhr, Akku-Diagnose, Endstand):

```
[3679 ms] Uhr: Control_1 war 0x80, jetzt 0x00: true
[3682 ms] Uhr: war Some(DateTime { date: Date { year: 2026, month: 12, day: 18 }, time: Time { hour: 0, minute: 12 }, second: 55 }), auf Bauzeitpunkt gestellt: true
[3715 ms] AKKU_DIAG vorheriger Lauf, mV je Sekunde ab Start: [4110, 4118, 4114, 4114, 4114, 4116, 4114, 4114, 4114, 4114, 4112, 4112, 4114, 4108, 4114, 4114, 4116, 4116, 4114, 4114, 4112, 41
[3733 ms] Uhr: 00:07:49 18.12.2026
[3767 ms] AKKU_DIAG vorheriger Lauf, mV je Sekunde ab Start: [4156, 4158, 4156, 4158, 4158, 4158, 4158, 4158, 4158, 4158, 4158, 4158, 4158, 4156, 4158, 4158, 4158, 4158, 4160, 4158, 4158, 41
[3679 ms] Uhr: 00:15:55 18.12.2026
[183771 ms] Anzeige: Refresh 49 bei 26.65 °C
[204704 ms] Anzeige: fertig nach 20932 ms
```
