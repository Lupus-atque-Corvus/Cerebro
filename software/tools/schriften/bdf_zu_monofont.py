#!/usr/bin/env python3
"""Erzeugt aus den BDF-Schriften in software/cerebro-core/fonts/ je ein 1-Bit-Atlasbild
(.raw) im Format von embedded-graphics `MonoFont` (ImageRaw<BinaryColor>).

Aufruf (nur Standardbibliothek): python software/tools/schriften/bdf_zu_monofont.py
Optional anderes Verzeichnis als Argument. Die Ausgabe ist reproduzierbar (byteweise gleich).

Atlas: 16 Zeichen je Zeile, Zelle = Schriftzelle (FONTBOUNDINGBOX), Zeilen auf ganze Bytes
aufgefüllt, höchstwertiges Bit links, 1 = Tinte. Reihenfolge der Zeichen (muss zu
`GLYPHS` in software/cerebro-core/src/ui/fonts.rs passen): U+0020 bis U+007E,
U+00A0 bis U+00FF, U+2026 (…), U+20AC (€). Die Platzierung im Feld entspricht dem Referenzrenderer
des Entwurfs (Glyph an gx - bx, Oberkante asc - (gy + gh)).
"""
import re
import sys
from pathlib import Path

CHARS_PER_ROW = 16
CODEPOINTS = list(range(0x20, 0x7F)) + list(range(0xA0, 0x100)) + [0x2026, 0x20AC]
FONTS = ["fixed-6x10", "fixed-7x13", "spleen-8x16", "spleen-12x24", "spleen-16x32"]


def parse_bdf(path):
    text = path.read_text(encoding="latin-1").replace("\r\n", "\n")  # CRLF-Checkout auf Windows
    w, h, bx, by = map(int, re.search(r"FONTBOUNDINGBOX (\d+) (\d+) (-?\d+) (-?\d+)", text).groups())
    glyphs = {}
    for block in text.split("STARTCHAR")[1:]:
        enc = int(re.search(r"ENCODING (-?\d+)", block).group(1))
        if enc < 0:
            continue
        gw, gh, gx, gy = map(int, re.search(r"BBX (\d+) (\d+) (-?\d+) (-?\d+)", block).groups())
        rows = re.search(r"BITMAP\n(.*?)\nENDCHAR", block, re.S).group(1).split()
        bits = [bin(int(r, 16))[2:].zfill(len(r) * 4)[:gw] for r in rows]
        glyphs[enc] = (gw, gh, gx, gy, bits)
    return w, h, bx, h + by, glyphs


def atlas(path):
    w, h, bx, asc, glyphs = parse_bdf(path)
    rows_n = -(-len(CODEPOINTS) // CHARS_PER_ROW)
    width, height = CHARS_PER_ROW * w, rows_n * h
    pix = [[0] * width for _ in range(height)]
    for n, cp in enumerate(CODEPOINTS):
        if cp not in glyphs:
            sys.exit(f"{path.name}: Zeichen U+{cp:04X} fehlt")
        gw, gh, gx, gy, bits = glyphs[cp]
        ox, oy = (n % CHARS_PER_ROW) * w, (n // CHARS_PER_ROW) * h
        top = asc - (gy + gh)
        for j, row in enumerate(bits):
            for i, b in enumerate(row):
                x, y = gx - bx + i, top + j
                if b == "1":
                    if not (0 <= x < w and 0 <= y < h):
                        sys.exit(f"{path.name}: U+{cp:04X} ragt aus der Zelle")
                    pix[oy + y][ox + x] = 1
    out = bytearray()
    for row in pix:
        for x0 in range(0, width, 8):
            out.append(int("".join(map(str, row[x0:x0 + 8])).ljust(8, "0"), 2))
    return out, w, h, asc


def main():
    base = Path(__file__).resolve().parent.parent.parent / "cerebro-core" / "fonts"
    base = Path(sys.argv[1]) if len(sys.argv) > 1 else base
    for name in FONTS:
        data, w, h, asc = atlas(base / f"{name}.bdf")
        (base / f"{name}.raw").write_bytes(data)
        print(f"{name}.raw: {len(data)} Byte, Zelle {w}x{h}, Oberlänge {asc}")


if __name__ == "__main__":
    main()
