# Cerebro Rev H: Zeichnungssatz

Normgerechter Zeichnungssatz zum Gehäuse Rev H und zur Ladestation, direkt aus dem CAD-Modell erzeugt (verdeckte Kanten per HLR, keine Handskizzen).

- `Cerebro_RevH_Zeichnungssatz.pdf`: alle 20 Blätter in einer Datei, Verzeichnis vorn.
- `PDF/`: jedes Blatt einzeln.
- `STEP/`: 3D-Modell je Teil, Dateiname = Sachnummer. Das Modell ist für nicht bemaßte Geometrie maßgebend.

## Blätter

| Sachnummer | Blatt | Inhalt | Format | Maßstab |
|---|---|---|---|---|
| CRB-H-ZV | 1/1 | Zeichnungsverzeichnis | A4 | – |
| CRB-H-0000 | 1/3 | Gerät: Zusammenbau, Ansichten, Hauptmaße, Montagehinweise | A3 | 2:1 |
| CRB-H-0000 | 2/3 | Gerät: Explosionsdarstellung mit Positionsnummern | A3 | 2:1 |
| CRB-H-0000 | 3/3 | Gerät: Stückliste (34 Positionen, DigiKey-Nummern) | A3 | – |
| CRB-H-0001 | 1/2 | Stromlaufplan Gerät und Ladestation | A3 | – |
| CRB-H-0001 | 2/2 | Verbindungsliste (Leitungen, Farben, Zuschnitt), Betriebsmittelliste | A3 | – |
| CRB-H-0100 | 1/2 | Frontschale: fünf Ansichten | A3 | 2:1 |
| CRB-H-0100 | 2/2 | Frontschale: Rückansicht, Schnitte A–A, B–B, Einzelheit Z 10:1, Formelemente A bis Q | A3 | 2:1 |
| CRB-H-0110 | 1/1 | Rückdeckel mit Schnitten C–C, D–D, Einzelheit Y 10:1 (Dichtnut, Zunge) | A3 | 2:1 |
| CRB-H-0120 | 1/1 | Taste HOCH | A4 | 5:1 |
| CRB-H-0121 | 1/1 | Taste RUNTER | A4 | 5:1 |
| CRB-H-0122 | 1/1 | Taste REC | A4 | 5:1 |
| CRB-H-0123 | 1/1 | Schieber | A4 | 5:1 |
| CRB-H-0124 | 1/1 | Lichtleiter | A4 | 10:1 |
| CRB-H-0125 | 1/1 | Tasterbock links (2 Stück) | A4 | 10:1 |
| CRB-H-0126 | 1/1 | Tasterbock rechts | A4 | 10:1 |
| CRB-H-0130 | 1/1 | Fensterscheibe | A4 | 2:1 |
| CRB-H-0200 | 1/1 | Ladestation: Zusammenbau, Explosion, Stückliste | A3 | 1:1 |
| CRB-H-0210 | 1/1 | Ladeschale mit Schnitt A–A und Formelementen | A3 | 2:1 |
| CRB-H-0211 | 1/1 | Dock-Deckel | A4 | 2:1 |

## Normen

Blattgrößen und Rahmen ISO 5457, Schriftfeld ISO 7200 mit Änderungsblock, Linien ISO 128-20, Ansichten und Schnitte ISO 128-30/-40/-50, Projektionsmethode 1 (ISO 5456-2), Bemaßung ISO 129-1, Stückliste ISO 7573, Schaltzeichen DIN EN 60617, Referenzkennzeichen DIN EN IEC 81346-2, Schrift ISO 3098 (osifont). Allgemeintoleranzen ISO 2768-c für die Gehäuseteile, ISO 2768-f für Kleinteile, Tolerierung nach ISO 8015.

## Bezugssystem

Gehäuseteile: x ab linker Außenfläche, y ab unterer Außenfläche, t ab Frontfläche nach hinten. Ladeschale: a ab linker Seitenfläche, h ab Standfläche, e ab Vorderkante. Lagen aller Formelemente stehen in den Tabellen der Blätter.

## Offene Punkte

- Frontschale, Formelemente L und M: Das CAD-Modell Rev H hat oben (x 32,1) und rechts (y 45,4) je eine Öffnung Ø1,8 mit Membrantasche. Die Gesamtdokumentation sagt, diese Stellen seien nicht geöffnet. Die Zeichnung folgt dem Modell. Vor dem Druck entscheiden und Modell oder Doku angleichen.
- Tasterbock rechts ist 0,59 dick und liegt an der Grenze von SLS. Alternative aus PET oder FR4 0,6 steht auf dem Blatt.
- Masse von Platine und Akku ist nicht gewogen, darum steht auf den Zusammenbauzeichnungen keine Gesamtmasse.

## Neu erzeugen

Die Skripte liegen in `05_Quellcode/zeichnungen/`. Voraussetzungen: Python 3, CadQuery 2.5 mit OCP 7.7, pypdf, `rsvg-convert` (librsvg) und die Schrift osifont. CadQuery 2.8 (OCP 7.8) passt nicht: `hlr.py` nutzt `TopoDS.Edge_s`, das dort fehlt. Ohne Administratorrechte geht es mit micromamba, zum Beispiel `micromamba create -p env -c conda-forge python=3.11 "cadquery=2.5" "ocp=7.7" librsvg pypdf fontconfig`, osifont nach `~/.local/share/fonts`.

```
cd hardware/rev-h/05_Quellcode/zeichnungen
python3 mkparts.py     # alle Teile als STEP nach brep/
python3 blaetter.py    # alle Blätter nach out_z/ (SVG, PDF, PNG) und Gesamt-PDF
```

Einzelne Blätter: `python3 blaetter.py fs1 fs2 rd` (Kürzel stehen am Ende von `blaetter.py`). Dabei entsteht keine neue Gesamt-PDF; die betroffenen Seiten in `Cerebro_RevH_Zeichnungssatz.pdf` dann mit pypdf austauschen.

## Änderungen

- Index B, 12.12.2026: CRB-H-0000 (Blatt 1 bis 3) und CRB-H-0001 (Blatt 1 und 2), Gate-Pulldown -R2 / Pos. 18 von 100 kΩ auf 4,7 kΩ (Vishay RCA06034K70FKEA). Neu erzeugt mit CadQuery 2.5.2 und OCP 7.7 unter WSL Ubuntu; die übrigen Blätter bleiben Index A. Gegenprobe: Das unveränderte Blatt CRB-H-0120 ist mit dieser Umgebung pixelgleich zum Original, bei Blatt 1 und 2 von CRB-H-0000 weicht nur das Schriftfeld ab.

Lizenz: CC BY-NC 4.0, wie das ganze Projekt.
