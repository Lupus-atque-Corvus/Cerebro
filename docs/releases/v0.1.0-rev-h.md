## Cerebro Hardware Rev H · 3D-Druck-Passprobe

Erste veröffentlichte Hardware-Revision des Erinnerungsgeräts Cerebro. Gehäuse, Ladestation und Verdrahtung sind konstruiert und per Kollisionsprüfung abgesichert. Der Stand ist für eine Passprobe im 3D-Druck gedacht, noch nicht für das CNC-Aluminiumgehäuse.

### Downloads

| Datei | Inhalt |
|---|---|
| `Cerebro-RevH-Druckteile-STL.zip` | 12 druckfertige Teile: Frontschale, Rückdeckel, 3 Tasten, Schieber, Lichtleiter, 3 Tasterböcke, Ladeschale und Bodendeckel in Druckorientierung |
| `Cerebro-RevH-Baugruppe-STL.zip` | komplette Baugruppe inkl. Platine, Akku-Platzhalter, Kaufteile, Dock und Zubehör |
| `Cerebro-RevH-STEP.zip` | Baugruppe mit Dock als STEP für CAD |
| `Cerebro-RevH-Bauanleitung.html` | interaktive Bauanleitung, 23 Schritte, offline |
| `Cerebro-RevH-3D-Viewer.html` | 3D-Viewer mit Explosionsansicht, Farbvarianten und Materialien |
| `Cerebro-RevH-Komplett.zip` | alles zusammen inkl. CadQuery-Quellcode und Planungsdokumenten |

### Eckdaten

- Gehäuse 40,0 × 54,2 × 17,4 mm, zweiteilig, PA12 SLS empfohlen (Gehäuse ca. 12 g)
- Basis Waveshare ESP32-S3-ePaper-1.54G mit Akku
- 3 Seitentasten E-Switch TL6340AF160Q, Vibrationsmotor Vybronics VC0825B002F, Status-LED hinter Lichtleiter, rastender Ein/Aus-Schieber
- Ladeschale im 45°-Keil mit 2 Pogo-Kontakten und 4 Magneten, Laden zusätzlich per USB-C
- Abgedichtet gegen Staub und Spritzwasser (Ziel)

### Bekannte offene Punkte

- Pin 1 von J1, Akku- und Lautsprechermaße, VBUS-Lötpunkt und GND am USB-Schirm am echten Board bestätigen
- Kopfmaße der Mill-Max-3024-Kontakte, Magnet-Haltekraft und Datenblatt TL6340 prüfen
- USB-C-Stopfen und TPU-Manschette für den Schieber sind noch nicht modelliert
- Kein BOOT-Zugang im Gehäuse; Wiederherstellung nur über USB-Serial-JTAG
- Firmware ist in Entwicklung; mit der Werksfirmware reagieren Tasten, Motor und LED noch nicht

Kordel immer mit Sollbruch-Verbinder verwenden. LiPo beim Löten abziehen.

Lizenz: CC BY-NC 4.0 für Hardware, Dokumentation und Quellcode. Nachbauen und verändern erlaubt, Verkaufen nicht. Details in NOTICE.md.
