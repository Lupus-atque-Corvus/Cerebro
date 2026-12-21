# Basis-Board: Waveshare ESP32-S3-ePaper-1.54 (Schwarz/Weiß) und 1.54G

Cerebro baut auf einem fertigen Board von Waveshare auf. Seit 18.12.2026 ist das Ziel das **Schwarz/Weiß-Board ESP32-S3-ePaper-1.54, SKU 32298, Version V2** (ohne Touch, mit Akkuanschluss, ESP32-S3-PICO-1-N8R8). Das vorhandene **1.54G** (Vierfarb-Panel GDEM0154F61H, Controller SSD2681) läuft weiter, bis das S/W-Board in Betrieb ist. Beide Platinen haben dieselben Außenmaße und dieselbe Pinbelegung (Vergleich in `docs/software/display-bw.md`).

| Datei | Im Repo | Inhalt |
|---|---|---|
| `Datenpaket_1.54G_Rev1.1.pdf` | ja | Maße, Bauteillagen und Sperrzonen des 1.54G für das Gehäuse (aus den Apache-2.0-Daten von Waveshare, siehe `NOTICE.md`) |
| `ESP32-S3-Touch-ePaper-1.54-Schematic.pdf` | nein, lokal | Schaltplan S/W-Board |
| `ESP32-S3-ePaper-1.54-Dimensions.zip` | nein, lokal | Maßzeichnung, DWG und STEP des S/W-Boards |
| `referenz/datenblaetter/` | nein, lokal | Datenblätter Good Display GDEY0154D67, GDEY0213B74, GDEY029T94 und Waveshare 1.54 V2 (Recherche Panel-Controller) |

Waveshare stellt Schaltplan und Maßdaten des S/W-Boards ohne Lizenz bereit (kein LICENSE im Repo `waveshareteam/ESP32-S3-ePaper-1.54`, auf den Waveshare-Seiten nur „Copyright 2026 Waveshare“). Sie bleiben deshalb lokal; `.gitignore` sorgt dafür. Bis 21.12.2026 lagen sie versehentlich doch im Repo; sie sind seitdem entfernt, stehen aber noch in der Git-Geschichte.

**Gerber-Daten gibt es nicht.** Waveshare bietet sie für dieses Board nirgends öffentlich an (weder Wiki, Shop noch GitHub `04_Hardware`). Wer sie braucht, muss beim Waveshare-Support anfragen.

## Holen

```
curl -L -o ESP32-S3-Touch-ePaper-1.54-Schematic.pdf https://github.com/waveshareteam/ESP32-S3-ePaper-1.54/raw/main/04_Hardware/Schematics/ESP32-S3-Touch-ePaper-1.54-Schematic.pdf
curl -L -o ESP32-S3-ePaper-1.54-Dimensions.zip https://github.com/waveshareteam/ESP32-S3-ePaper-1.54/raw/main/04_Hardware/Dimensions/ESP32-S3-ePaper-1.54.zip
```

| Datei | SHA-256 (Abruf 18.12.2026) |
|---|---|
| `ESP32-S3-Touch-ePaper-1.54-Schematic.pdf` | `be6871527a397606189fff060750326003197ac828e2f0e499ad1206104aee2e` |
| `ESP32-S3-ePaper-1.54-Dimensions.zip` | `0d4c2a200ac27ffc7e835f45680a93471ef73b972c926805f0ead8b7f150dbf7` |

## Befunde aus dem Schaltplan (S/W-Board)

- **J1** (2 × 6): 1 GPIO1, 2 VSYS, 3 GPIO2, 4 3V3, 5 GPIO3, 6 GND, 7 USB D− (GPIO19), 9 USB D+ (GPIO20), 8 und 10 I²C (GPIO47 SDA, GPIO48 SCL; welcher Pin welcher ist, am Board prüfen), 11 GPIO43, 12 GPIO44. Grundlage für die Zusatzplatine (Roadmap, Phase H).
- **PWR** (Key2) hängt als BAT_KEY an GPIO18 und schaltet über T2/Q4/Q5 den Akkupfad ein; GPIO17 (BAT_Control) hält ihn danach. **BOOT** (Key1) an GPIO0. Beide liegen nicht an J1.
- **Laden:** ETA6098, Ladestrom über R35 (820 kΩ = 0,2 A; 360 kΩ = 0,5 A; 220 kΩ = 0,8 A). Eingang ist VBUS der USB-C-Buchse, nicht an J1.
- **Akku** an J6 (2-polig), **Lautsprecher** an J2 (2-polig, Ausgang NS4150B), **Mikrofon** MIC2 auf der Platine.
- **Status-LED** L2: rot = Laden (STAT des ETA6098), grün = GPIO3.
- E-Paper-Signale EPD_CS, SCLK, SDI, BUSY, RST wie in `docs/software/display-bw.md`; die Touch-Leitungen (EPD_TP_*) sind nur bei der Touch-Variante bestückt.

## Offen (am gelieferten S/W-Board messen)

- Pin 1 und Rastermaß von J1, Lage der Pads von PWR und VBUS für die Zusatzplatine (BOOT bleibt per Nadelloch erreichbar, siehe `hardware/rev-j/README.md`).
- Panel: Vorderkante bis Platine, Lage der aktiven Fläche, Höhe über der Platine (STEP: rund 0,5 mm flacher als 1.54G, nicht bestätigt).
- Akkustecker J6 (Typ, Lage), Lautsprecher-Maße.
