# Archiv

Hier liegt, was nicht mehr gilt, aber als Nachweis oder Nachschlagewerk bleiben soll. Nichts davon wird weiterentwickelt. Was im Archiv steht, ist **kein** gültiger Stand: Maße, Pins und Entscheidungen hier können überholt sein. Es gilt `docs/roadmap.md`, die Spezifikation und `hardware/`.

Archiviert am 21.12.2026 (Überarbeitung aller Stände, Roadmap Phase 0).

| Ordner | Inhalt | Warum archiviert | Ersetzt durch |
|---|---|---|---|
| `hardware-rev-h/rev-h/` | Gehäuse Rev H (CadQuery-Skripte Rev B bis H, STL, STEP, Zeichnungssatz, 3D-Viewer, Prüfskripte) | Rev H wurde nie gebaut. Das neue Konzept (Querformat, Zusatzplatine statt Freiverdrahtung, größerer Akku) löst es ab | Roadmap Phase H und G (`hardware/rev-j`, sobald angelegt) |
| `hardware-rev-h/bauanleitung/` | Interaktive Bauanleitung Rev H (eine HTML-Datei) | gehört zu Rev H (J1 auslöten, Freiverdrahtung) | neue Bauanleitung in Phase G |
| `hardware-rev-h/bilder/` | Renderings Rev H (hero, explosion, dock, innen) | zeigen Rev H | neue Renderings in Phase G |
| `hardware-rev-h/release-v0.1.0-rev-h.md` | Notizen zum Release v0.1.0-rev-h | Release bleibt auf GitHub, die Notizen gehören zu Rev H | – |
| `planung-2026-12/` | Projektübersicht 08.12.2026, Konzeptsammlung Rev 0.4, Funktionskatalog | Planungsstand vor den Entscheidungen vom 18. bis 20.12.2026 (Gerät spricht selbst mit OpenAI, S/W-Board, Querformat) | Spezifikation und Roadmap |
| `software/auftrag-display.md` | Auftrag Display (G-Panel, Teil 1 bis 3) | erledigt bzw. durch den Wechsel auf das S/W-Board hinfällig | `docs/software/display-bw.md` |
| `software/anfrage-good-display.md` | Entwurf einer Anfrage an Good Display (Waveform des G-Panels) | durch den Wechsel auf das S/W-Board hinfällig | – |
| `android-webview/` | Android-App als Java-WebView auf die Web-Oberfläche des PC-Hosts | Entscheidung 19.12.2026: Flutter-App mit Synchronisation; die Web-Ansicht läuft inzwischen auf dem Gerät | Roadmap Phase A |

Zurückholen: Dateien sind nur verschoben, `git log --follow <pfad>` zeigt ihre Geschichte. Rev H lässt sich weiter mit CadQuery erzeugen (`hardware-rev-h/rev-h/README.md`, Abschnitt 10).
