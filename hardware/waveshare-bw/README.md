# Waveshare ESP32-S3-ePaper-1.54 (Schwarz/Weiß): Herstellerunterlagen

Stand 18.12.2026. Die Dateien selbst liegen **nicht** im Repository: Waveshare stellt sie ohne Lizenz bereit (kein LICENSE im Repo `waveshareteam/ESP32-S3-ePaper-1.54`, auf den Waveshare-Seiten nur „Copyright 2026 Waveshare“). Hier stehen Quelle und Prüfsumme; der Ordner ignoriert alle heruntergeladenen Dateien (`.gitignore`).

**Gerber-Daten gibt es nicht.** Waveshare bietet sie für dieses Board nirgends öffentlich an (weder Wiki, Shop noch GitHub `04_Hardware`, dort nur `Dimensions` und `Schematics`). Wer sie braucht, muss sie beim Waveshare-Support anfragen.

## Holen

```
curl -L -o ESP32-S3-Touch-ePaper-1.54-Schematic.pdf https://github.com/waveshareteam/ESP32-S3-ePaper-1.54/raw/main/04_Hardware/Schematics/ESP32-S3-Touch-ePaper-1.54-Schematic.pdf
curl -L -o ESP32-S3-ePaper-1.54-Dimensions.zip https://github.com/waveshareteam/ESP32-S3-ePaper-1.54/raw/main/04_Hardware/Dimensions/ESP32-S3-ePaper-1.54.zip
```

| Datei | SHA-256 (Abruf 18.12.2026) | Inhalt |
|---|---|---|
| `ESP32-S3-Touch-ePaper-1.54-Schematic.pdf` | `be6871527a397606189fff060750326003197ac828e2f0e499ad1206104aee2e` | Schaltplan, laut Waveshare für S/W und Touch (Dateiname Touch); V1/V2 nicht angegeben |
| `ESP32-S3-ePaper-1.54-Dimensions.zip` | `0d4c2a200ac27ffc7e835f45680a93471ef73b972c926805f0ead8b7f150dbf7` | Maßzeichnung (PDF, Stand 20250818), DWG und 3D-Modell (STP, 9,4 MB) des Boards ohne Touch |

## Befunde aus dem Schaltplan

- BAT_KEY hängt an GPIO18 (wie beim 1.54G). Damit ist PWR auch beim S/W-Board GPIO18.
- E-Paper-Signale EPD_CS, SCLK, SDI, BUSY, RST wie in `docs/software/display-bw.md`; die Touch-Leitungen (EPD_TP_*) sind nur bei der Touch-Variante bestückt.

## Offen

- Ob die Außenmaße und das 3D-Modell zu `hardware/rev-h` passen: STP in das Gehäuse-CAD laden und mit dem 1.54G-Modell überlagern.
- Lizenz: für eine Aufnahme der Dateien ins Repo Erlaubnis von Waveshare einholen oder die Dateien nur lokal halten.
