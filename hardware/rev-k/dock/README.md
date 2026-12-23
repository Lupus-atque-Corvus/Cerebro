# Dock-Platine K1

Stand 23.12.2026. KiCad 10. Gezeichnet und gerechnet, **nicht gebaut, nicht bestellt, nicht gemessen**. Belegarten wie in [`../README.md`](../README.md).

Die Platine nimmt 5 V aus USB-C, begrenzt den Strom und gibt sie erst an die Federstifte, wenn das Gerät liegt. Daten laufen nicht über das Dock.

**Netzteil:** 5 V mit mindestens 1 A. Ein USB-2.0-Anschluss am PC garantiert nur 0,5 A, das Dock begrenzt erst bei 0,50 bis 0,65 A.

| Oben | Unten |
|---|---|
| ![Oberseite](bilder/oben.png) | ![Unterseite](bilder/unten.png) |

## Schaltung

[Schaltplan als PDF](dock-schaltplan.pdf)

| Block | Festlegung | Grund |
|---|---|---|
| Eingang | je 5,1 kΩ an CC1 und CC2, D+, D− und SBU offen, 10 µF und 100 nF | nur so liefert ein C-auf-C-Netzteil 5 V |
| Schalter | TPS25200DRVR, R4 = 169 kΩ 1 %: 504 / 573 / 648 mA [R] | Bedarf 0,49 A [R] |
| Pins | 1 OUT, 2 ILIM, 3 FAULT, 4 EN, 5 GND, 6 IN, Pad 7 an GND | [D] TI SLVSCJ0F, Tabelle 4-1 |
| FAULT | offen | keine Anzeige im Dock, Open-Drain-Ausgang |
| Ausgang | SMF5.0A und 10 µF | den ESD-Puls fängt vor allem der Kondensator. Die TVS klemmt erst bei 9,2 V, der TPS25200 verträgt am Ausgang 7 V [D] |
| Entladewiderstand | **keiner nötig** | der TPS25200 entlädt den Ausgang selbst über 480 Ω, höchstens 625 Ω [D S. 4, 12] |

### Erkennung: R5 = 10 kΩ und R7 = 470 Ω, nicht 100 kΩ und 1 kΩ

| Zustand | Gate Q1 [R] | EN | Stift Plus |
|---|---|---|---|
| Dock leer | 4,5 V | LOW | stromlos |
| Gerät liegt, DET an Masse | 0,22 V | HIGH | 5 V |
| Gerät verkehrt herum, DET am Pluskontakt | **1,5 bis 2,4 V** | LOW | stromlos |

Q1 schaltet zwischen 0,65 und 1,45 V [D]. Verkehrt herum hängt DET am Pluskontakt der Zusatzplatine: 10 kΩ nach GND und, sobald deren ideale Diode leitet, noch einmal 10 kΩ an VBUS, zusammen rund 5 kΩ.

| R5 / R7 | liegt | verkehrt herum, 5,0 V / 4,5 V am Eingang | Urteil |
|---|---|---|---|
| 100 kΩ / 1 kΩ (Konzept) | 0,05 V | 0,26 V / 0,24 V | Dock bleibt an, dauerhaft bis 0,65 A in die Masse des Geräts |
| 15 kΩ / 1 kΩ | 0,31 V | 1,36 V / 1,22 V | schaltet nicht mit jedem AO3400A ab |
| **10 kΩ / 470 Ω** | 0,22 V | 1,69 V / 1,52 V | schaltet immer ab |

Es bleibt ein Stoß von rund 3 bis 60 ms, bis die Kondensatoren im Gerät geladen sind [R]. Preis dafür: 0,5 mA mehr Strom aus dem Netzteil, solange das Gerät liegt. Ändern sich die Widerstände am Ladepfad der Zusatzplatine, neu rechnen.

C4 (1 µF) fängt ESD am offen liegenden DET-Stift ab: 8 kV aus 150 pF heben das Gate um 1,2 V [R]. Mit 100 nF wären es 12 V, die Grenze des AO3400A.

## Reihenfolge der Kontakte

**Vom Benutzer aus, mit Blick auf das Display: links Plus, Mitte GND, rechts DET.** Raster 4,5 mm.

| Blickrichtung | links | Mitte | rechts |
|---|---|---|---|
| von vorn auf das Display | Plus | GND | DET |
| von oben auf die Dock-Platine, „VORN“ unten im Bild | Plus | GND | DET |
| von unten auf das Gerät, Displayseite unten im Bild | **DET** | GND | **Plus** |

Die Fußplatine sieht man beim Bestücken der Kontakte von unten. Für sie gilt also die letzte Zeile, sie ist **gespiegelt** zur Dock-Platine. In den Koordinaten von `../cad/bauraum.py` (Blick von vorn) liegt Plus bei x = 13,0, GND bei 17,5 und DET bei 22,0 mm.

## Mechanik

Das Gerät lehnt 15° nach hinten. Die Platine liegt senkrecht zur Hochachse des Geräts, also ebenfalls um 15° gekippt: Die hintere Kante mit der USB-Buchse ist die tiefste. Nur so drücken die Federstifte gerade.

Maße ab der hinteren linken Ecke, Blick von oben (x nach rechts, y nach vorn):

| Punkt | Maß (mm) | Grund |
|---|---|---|
| Umriss | 40 × 34, Eckradius 2, 1,6 dick | schmaler als das Gerät (42,9). Die Tiefe reicht für die Gerätefläche plus USB-Buchse |
| Federstifte | x = 15,5 / 20 / 24,5, y = 25 | im Gerät liegt die Kontaktachse 8,3 hinter der Vorderseite und 6,75 vor der Rückseite [R aus `gehaeuse.py`]. Das Gerät steht damit über y = 18,25 bis 33,3 |
| USB-C | Mitte x = 20, Öffnung 0,5 über der hinteren Kante | Kabel geht nach hinten weg. Die Buchse (3,3 hoch) liegt hinter dem Gerät, nicht darunter |
| Löcher | 4 × 2,2 für M2, je 3 von den Kanten | alle Stifte liegen innerhalb des Lochvierecks, die Federkraft (rund 1,8 N) kippt die Platine nicht |
| Auflage des Geräts | 5,8 über der Platinenoberseite | Stift 6,48 hoch, Arbeitshub 0,70 [D] |
| Bauteile unter dem Gerät | höchstens 1,5 hoch | darüber bleibt Platz für die 2 mm dicken Magnete im Dockdeckel |
| Höhe über dem Tisch | Mitte der USB-Öffnung mindestens 11 | ein gerader Stecker (rund 30 lang, 6,5 dick [A]) zeigt 15° nach unten. Die Unterkante des Geräts liegt dann rund 22 über dem Tisch [R]. Ein Winkelstecker spart Höhe |

## Dock und USB-Kabel gleichzeitig

Steckt zusätzlich ein USB-Kabel oben im Gerät, liegen beide Quellen an VBUS des Waveshare-Boards.

- **Gerät und Dock:** kein Schaden erwartet. Zum Dock sperrt die ideale Diode auf der Zusatzplatine.
- **USB-Quelle am Kabel:** Das Dock kann bis zu 0,65 A rückwärts einspeisen, vor allem in einen ausgeschalteten PC. Viele Ports sperren das, verlassen kann man sich darauf nicht [A].

| Weg | Wirkung | Aufwand | Urteil |
|---|---|---|---|
| Schaltung im Dock | keine: Das Dock sieht nur die eigene Leitung und kann ein Kabel am Gerät nicht erkennen | – | geht nicht |
| Firmware | erkennt nur einen laufenden PC, gerade der ausgeschaltete fällt durch | – | geht nicht zuverlässig |
| Kappe am Dock über der USB-Öffnung | sperrt mechanisch | Bügel bis rund 96 mm Höhe, das Gerät lässt sich nicht mehr von oben einsetzen | verworfen |
| Zweite ideale Diode zwischen USB-Buchse und VBUS des Boards | löst das Problem vollständig | rund 1 €, dazu eine Leiterbahn am Waveshare-Board trennen. Ob sie erreichbar ist, ist nicht geprüft | erst bei einer eigenen Hauptplatine |
| **Bewusst akzeptieren** | Strom ist auf 0,65 A begrenzt | 0 €, Hinweis am Dock: „USB-Kabel nur ohne Dock“ | **Empfehlung für K1** |

Flashen und Konsole laufen also außerhalb des Docks. Die Freigabe durch Traum steht aus.

## Fertigung

- JLCPCB Standard: 2 Lagen, 1,6 mm, 1 oz, ENIG. Kleinste Leiterbahn 0,2 mm, Abstand 0,2 mm, Bohrung 0,3 mm.
- `fertigung/dock-gerber.zip` hochladen, dazu `dock-stueckliste.csv` und `fertigung/dock-bestueckung.csv`. Die Liste enthält die Drehung für die Nulllage der LCSC-Footprints: gegenüber KiCad Q1 und J1 +180°, U1 +270°. **Q1 ist belegt, J1 wahrscheinlich, U1 nur vermutet: alle drei und D1 in der Vorschau an Pin 1 prüfen, vorher nicht bestellen.**
- Die drei Federstifte führt LCSC nicht. Sie fehlen deshalb in der Bestückungsliste und werden von Hand gelötet: senkrecht, am besten in der gedruckten Dockdecke als Lehre.

| Prüfung (22.12.2026, `kicad-cli` 10.0.9) | Ergebnis |
|---|---|
| ERC | 0 Fehler, 0 Warnungen |
| DRC mit `--schematic-parity --refill-zones` | 0 Fehler, 2 Warnungen, 0 offene Verbindungen, 0 Abweichungen vom Schaltplan |

Die zwei Warnungen (`silk_edge_clearance`) sind gewollt: Der Umriss der USB-Buchse im Bestückungsdruck läuft über die Platinenkante, weil die Buchse dort 0,5 mm übersteht.

**Vor dem ersten Einlegen messen:** Durchgang Plus gegen GND, 0 V an Plus bei leerem Dock, 5 V erst mit DET an GND, Abschaltung bei Kurzschluss.

## Dateien

| Pfad | Inhalt |
|---|---|
| `dock.kicad_pro`, `.kicad_sch`, `.kicad_pcb` | KiCad-Projekt |
| `dock.kicad_sym`, `dock.pretty/`, `dock.3dshapes/` | eigene Symbole (TPS25200, Federstift), Footprint nach Mill-Max-Datenblatt, vereinfachte 3D-Körper |
| `dock.step` | Platine mit Bauteilen für das Gehäuse |
| `dock-schaltplan.pdf`, `dock-stueckliste.csv`, `bilder/`, `fertigung/` | Ausgaben |
