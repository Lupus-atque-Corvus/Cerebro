# Schriften der Geräte-Oberfläche

`bdf_zu_monofont.py` erzeugt aus den BDF-Dateien in `software/cerebro-core/fonts/` je einen
1-Bit-Atlas (`*.raw`) im Format von `embedded-graphics::mono_font::MonoFont`. Die Atlanten
liegen im Flash (`include_bytes!` in `software/cerebro-core/src/ui/fonts.rs`).

Aufruf aus dem Repo-Wurzelordner, nur Python 3 und Standardbibliothek:

```
python software/tools/schriften/bdf_zu_monofont.py
```

Optional ein anderes Verzeichnis als Argument. Die Ausgabe ist reproduzierbar. Nach jeder
Änderung an Schriften oder Zeichenliste die `.raw`-Dateien neu erzeugen und mit einchecken.

Aufbau des Atlas: 16 Zeichen je Zeile, Zelle = Schriftzelle (F6 6 × 10, F7 7 × 13,
F8 8 × 16, F12 12 × 24, F16 16 × 32), höchstwertiges Bit links, 1 = Tinte. Zeichenreihenfolge:
U+0020 bis U+007E, U+00A0 bis U+00FF, U+2026 (…). Dieselbe Reihenfolge steht in
`Glyphs::index` in `fonts.rs`. Zeichen außerhalb erscheinen als „?“. Fehlt ein Zeichen in
einer BDF-Datei, bricht das Skript ab.

Lizenzen: siehe `NOTICE.md`. Spleen (BSD 2-Clause): `software/cerebro-core/fonts/SPLEEN-LICENSE.txt`.
Misc Fixed: Public Domain.
