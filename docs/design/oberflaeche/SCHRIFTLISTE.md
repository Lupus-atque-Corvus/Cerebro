# Schriftliste

Alle Schriften sind native Bitmap-Schriften (BDF, 1 Bit). Es wurde nichts umgerechnet. Zeichensatz geprüft: Ä Ö Ü ä ö ü ß ° … · sind in allen verwendeten Schriften vorhanden.

| Kürzel | Name | Zelle | Einsatz | Quelle | Lizenz |
|---|---|---|---|---|---|
| F6 | Misc Fixed 6x10 | 6 × 10 | Akku, Statuszeile, Etiketten, Tastenhinweise | X11 misc-fixed, BDF aus https://github.com/olikraus/u8g2 (`tools/font/bdf/6x10.bdf`) | Public Domain (Vermerk in der Datei: „Public domain font. Share and enjoy.“) |
| F7 | Misc Fixed 7x13 | 7 × 13 | Fließtext (Briefing, Meldungstexte, Aufgaben samt Fälligkeit, Monat) | X11 misc-fixed, BDF aus https://github.com/olikraus/u8g2 (`tools/font/bdf/7x13.bdf`) | Public Domain („Public domain font. Share and enjoy.“) |
| F8 | Spleen 8x16 | 8 × 16 | Haupttext (Menü, Termin, Einstellungen, Info, Passwortseite) | https://github.com/fcambus/spleen (Version 2.1.0) | BSD 2-Clause, Text in `quellen/fonts/SPLEEN-LICENSE.txt` |
| F12 | Spleen 12x24 | 12 × 24 | Titel (Wochentag-Zahl, Meldungstitel, Plugin-Name, Netzname) | wie F8 | wie F8 |
| F16 | Spleen 16x32 | 16 × 32 | Hauptaussage (REC, PAUSE, Passwort) | wie F8 | wie F8 |

Hinweise
- Fettdruck bei „REC“ und „PAUSE“ entsteht durch doppeltes Zeichnen mit 1 px Versatz (keine eigene Schrift).
- Die Zellgrößen F7 bis F16 erfüllen die Untergrenze 7 × 13 für Fließtext. F6 steht nur in Akkuanzeige, Statuszeile, Etiketten und Tastenhinweisen (Obergrenze 6 × 10 eingehalten). Titel und Hauptaussagen: F12 (12 × 24) und F16 (16 × 32).
- Die Quelle für F6 und F7 ist das u8g2-Repository. Die Dateien tragen den Public-Domain-Vermerk des X11-Originals.
