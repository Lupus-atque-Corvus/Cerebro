//! Bitmap-Schriften der Oberfläche (Entwurf 1, Schriftliste F6 bis F16).
//!
//! Die Atlanten (`fonts/*.raw`) erzeugt `software/tools/schriften/bdf_zu_monofont.py`
//! aus den BDF-Dateien daneben. Sie liegen im Flash (`include_bytes!`), nichts wird
//! ins RAM kopiert. Lizenzen: siehe `NOTICE.md`.

use embedded_graphics::image::ImageRaw;
use embedded_graphics::mono_font::mapping::GlyphMapping;
use embedded_graphics::mono_font::{DecorationDimensions, MonoFont};
use embedded_graphics::prelude::Size;

/// Zeichen je Atlaszeile, wie im Skript.
const CHARS_PER_ROW: u32 = 16;

/// Zuordnung Zeichen zu Atlasposition: U+0020 bis U+007E, U+00A0 bis U+00FF, U+2026, U+20AC.
/// Typografische Anführungszeichen und Striche fehlen in den Schriften und erscheinen gerade,
/// andere unbekannte Zeichen als „?“.
struct Glyphs;

impl GlyphMapping for Glyphs {
    fn index(&self, c: char) -> usize {
        match c as u32 {
            n @ 0x20..=0x7E => (n - 0x20) as usize,
            n @ 0xA0..=0xFF => (n - 0xA0) as usize + 95,
            0x2026 => 95 + 96,
            0x20AC => 95 + 97,
            0x2010..=0x2015 | 0x2212 => (b'-' - 0x20) as usize,
            0x2018..=0x201B => (b'\'' - 0x20) as usize,
            0x201C..=0x201F => (b'"' - 0x20) as usize,
            _ => (b'?' - 0x20) as usize,
        }
    }
}

static GLYPHS: Glyphs = Glyphs;

macro_rules! font {
    ($name:ident, $file:literal, $w:literal, $h:literal, $baseline:literal) => {
        /// Bitmap-Schrift, Zelle $w × $h.
        pub static $name: MonoFont<'static> = MonoFont {
            image: ImageRaw::new(
                include_bytes!(concat!("../../fonts/", $file, ".raw")),
                CHARS_PER_ROW * $w,
            ),
            glyph_mapping: &GLYPHS,
            character_size: Size::new($w, $h),
            character_spacing: 0,
            baseline: $baseline,
            underline: DecorationDimensions::default_underline($h),
            strikethrough: DecorationDimensions::default_strikethrough($h),
        };
    };
}

font!(F6, "fixed-6x10", 6, 10, 7);
font!(F7, "fixed-7x13", 7, 13, 10);
font!(F8, "spleen-8x16", 8, 16, 11);
font!(F12, "spleen-12x24", 12, 24, 18);
font!(F16, "spleen-16x32", 16, 32, 25);
