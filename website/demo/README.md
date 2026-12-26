# Produktdemo

Statische Seite ohne Build-Schritt: `index.html`, `szene.js` (3D), `app.js` (Ablauf und Texte). Sie zeigt den **geplanten Endstand**; Namen, Termine und Aufnahmen sind erfunden. Sie lädt nichts von fremden Servern und setzt keine Cookies.

Ansehen: `python -m http.server` in diesem Ordner, dann http://localhost:8000. Auf GitHub Pages liegt sie unter `/demo/`, zusammengestellt von `.github/workflows/web-flasher.yml`.

| Datei | Herkunft |
|---|---|
| `daten/modell.js` | Netze aus `hardware/rev-k/cad/gehaeuse.py` und `bilder.py`, Branch `hw/zusatzplatine-sensor`, Commit `61b1c48` |
| `daten/oberflaeche.js` | `software/cerebro-core` als WebAssembly, Branch `core/panel-lage`, Commit `54a39ba`; für die Demo ergänzt um Seiten für Frage, Antwort, Briefing und Dock sowie englische Texte |
| `platine-*.jpg` | gezeichnet aus den Gerber-Dateien der Zusatzplatine K2 |
| `lib/`, `lizenzen/` | siehe `NOTICE.md` |

Die Daten sind Momentaufnahmen und ändern sich nicht mit dem Code. Gespielt sind Transkription, Einordnung, Antworten und die Handy-App.
