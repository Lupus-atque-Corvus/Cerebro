//! Framebuffer mit 1 Bit je Pixel für das Panel GDEY029T94, hochkant.
//!
//! [`WIDTH`] und [`HEIGHT`] sind die einzige Stelle mit den Panelmaßen; Oberfläche,
//! Treiber und Vorschau leiten alles andere davon ab.
//!
//! Gespeichert wird in Panel-Ausrichtung: Zeile für Zeile, je Zeile
//! [`ROW_BYTES`] Byte, höchstwertiges Bit links. Ein gesetztes Bit ist schwarz
//! ([`BinaryColor::On`]), wie bei PBM. Die Drehung um 180° wirkt beim
//! Zeichnen; der Treiber sendet den Puffer immer unverändert.

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::{Dimensions, DrawTarget, OriginDimensions, Pixel, Size};
use embedded_graphics::primitives::Rectangle;

/// Breite des Panels in Pixel.
pub const WIDTH: u32 = 128;
/// Höhe des Panels in Pixel.
pub const HEIGHT: u32 = 296;
/// Bytes je Zeile.
pub const ROW_BYTES: usize = (WIDTH as usize).div_ceil(8);
/// Größe des Puffers in Byte.
pub const BYTES: usize = ROW_BYTES * HEIGHT as usize;

/// Fehler beim Lesen eines PBM-Bildes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbmError {
    /// Kein gültiger Kopf (erwartet: `P4`, Breite, Höhe).
    Header,
    /// Das Bild ist nicht [`WIDTH`] × [`HEIGHT`].
    Size(u32, u32),
    /// Weniger Pixeldaten als im Kopf angegeben.
    Short,
}

/// Rechteckiger Bereich in Panel-Koordinaten, waagrecht auf ganze Bytes
/// ausgerichtet (Vielfache von 8 Pixel), wie es Teilfenster-Befehle verlangen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    /// Linke Kante, Vielfaches von 8.
    pub x: u32,
    /// Obere Kante.
    pub y: u32,
    /// Breite, Vielfaches von 8.
    pub width: u32,
    /// Höhe.
    pub height: u32,
}

impl Area {
    /// Ganze Fläche des Panels.
    pub const FULL: Self = Self {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
    };

    /// Fläche in Pixel.
    #[must_use]
    pub const fn pixels(&self) -> u32 {
        self.width * self.height
    }
}

/// 1-Bit-Puffer, [`WIDTH`] × [`HEIGHT`].
#[derive(Clone, PartialEq, Eq)]
pub struct Framebuffer {
    bits: [u8; BYTES],
    rotate_180: bool,
}

impl core::fmt::Debug for Framebuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let black = self.bits.iter().map(|b| b.count_ones()).sum::<u32>();
        f.debug_struct("Framebuffer")
            .field("rotate_180", &self.rotate_180)
            .field("black_pixels", &black)
            .finish()
    }
}

impl Framebuffer {
    /// Weißer Puffer.
    #[must_use]
    pub const fn new(rotate_180: bool) -> Self {
        Self {
            bits: [0; BYTES],
            rotate_180,
        }
    }

    /// Rohdaten in Panel-Ausrichtung, 1 = schwarz.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; BYTES] {
        &self.bits
    }

    /// Ob beim Zeichnen um 180° gedreht wird.
    #[must_use]
    pub const fn rotate_180(&self) -> bool {
        self.rotate_180
    }

    /// Setzt die Drehung für folgendes Zeichnen; der Inhalt bleibt.
    pub fn set_rotate_180(&mut self, rotate_180: bool) {
        self.rotate_180 = rotate_180;
    }

    /// Alles weiß.
    pub fn clear_white(&mut self) {
        self.bits = [0; BYTES];
    }

    /// Pixel in Panel-Koordinaten (ohne Drehung) lesen, `true` = schwarz.
    #[must_use]
    pub fn is_black(&self, x: u32, y: u32) -> bool {
        if x >= WIDTH || y >= HEIGHT {
            return false;
        }
        let (index, mask) = Self::locate(x, y);
        self.bits[index] & mask != 0
    }

    const fn locate(x: u32, y: u32) -> (usize, u8) {
        let index = y as usize * ROW_BYTES + x as usize / 8;
        let mask = 0x80u8 >> (x % 8);
        (index, mask)
    }

    fn set(&mut self, x: u32, y: u32, black: bool) {
        let (x, y) = if self.rotate_180 {
            (WIDTH - 1 - x, HEIGHT - 1 - y)
        } else {
            (x, y)
        };
        let (index, mask) = Self::locate(x, y);
        if black {
            self.bits[index] |= mask;
        } else {
            self.bits[index] &= !mask;
        }
    }

    /// Liest ein Bild im Format PBM P4 (binär, 1 = schwarz), genau [`WIDTH`] × [`HEIGHT`].
    ///
    /// Das Bild wird wie beim Zeichnen gedreht, wenn `rotate_180` gesetzt ist.
    ///
    /// # Errors
    ///
    /// [`PbmError`] bei falschem Kopf, falscher Größe oder zu wenig Daten.
    pub fn from_pbm(data: &[u8], rotate_180: bool) -> Result<Self, PbmError> {
        let mut pos = 0;
        let mut next_token = |data: &[u8]| -> Option<(usize, usize)> {
            loop {
                while data.get(pos).is_some_and(u8::is_ascii_whitespace) {
                    pos += 1;
                }
                if data.get(pos) == Some(&b'#') {
                    while data.get(pos).is_some_and(|&b| b != b'\n') {
                        pos += 1;
                    }
                    continue;
                }
                let start = pos;
                while data.get(pos).is_some_and(|b| !b.is_ascii_whitespace()) {
                    pos += 1;
                }
                return (pos > start).then_some((start, pos));
            }
        };
        let (a, b) = next_token(data).ok_or(PbmError::Header)?;
        if &data[a..b] != b"P4" {
            return Err(PbmError::Header);
        }
        let mut dims = [0u32; 2];
        for dim in &mut dims {
            let (a, b) = next_token(data).ok_or(PbmError::Header)?;
            *dim = core::str::from_utf8(&data[a..b])
                .ok()
                .and_then(|t| t.parse().ok())
                .ok_or(PbmError::Header)?;
        }
        if dims != [WIDTH, HEIGHT] {
            return Err(PbmError::Size(dims[0], dims[1]));
        }
        // Genau ein Leerzeichen trennt den Kopf von den Pixeln.
        let pixels = data.get(pos + 1..).ok_or(PbmError::Short)?;
        if pixels.len() < BYTES {
            return Err(PbmError::Short);
        }
        let mut fb = Self::new(rotate_180);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let byte = pixels[y as usize * ROW_BYTES + x as usize / 8];
                fb.set(x, y, byte & (0x80 >> (x % 8)) != 0);
            }
        }
        Ok(fb)
    }

    /// Kleinster byte-ausgerichteter Bereich, in dem sich `self` und `other`
    /// unterscheiden. `None`, wenn beide gleich sind.
    #[must_use]
    pub fn changed_area(&self, other: &Self) -> Option<Area> {
        let mut rows: Option<(usize, usize)> = None;
        let mut cols: Option<(usize, usize)> = None;
        for row in 0..HEIGHT as usize {
            let start = row * ROW_BYTES;
            let a = &self.bits[start..start + ROW_BYTES];
            let b = &other.bits[start..start + ROW_BYTES];
            if a == b {
                continue;
            }
            rows = Some(rows.map_or((row, row), |(first, _)| (first, row)));
            let first = (0..ROW_BYTES).find(|&i| a[i] != b[i]).unwrap_or(0);
            let last = (0..ROW_BYTES).rfind(|&i| a[i] != b[i]).unwrap_or(0);
            cols = Some(cols.map_or((first, last), |(f, l)| (f.min(first), l.max(last))));
        }
        let ((top, bottom), (left, right)) = (rows?, cols?);
        Some(Area {
            x: left as u32 * 8,
            y: top as u32,
            width: (right - left + 1) as u32 * 8,
            height: (bottom - top + 1) as u32,
        })
    }
}

impl OriginDimensions for Framebuffer {
    fn size(&self) -> Size {
        Size::new(WIDTH, HEIGHT)
    }
}

impl DrawTarget for Framebuffer {
    type Color = BinaryColor;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let bounds: Rectangle = self.bounding_box();
        for Pixel(point, color) in pixels {
            if bounds.contains(point) {
                // contains() stellt sicher, dass beide Koordinaten im Bild liegen.
                self.set(point.x as u32, point.y as u32, color.is_on());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_graphics::prelude::*;
    use embedded_graphics::primitives::PrimitiveStyle;

    fn pbm(width: u32, height: u32, fill: u8, len: usize) -> Vec<u8> {
        let mut v = format!("P4\n# Kommentar\n{width} {height}\n").into_bytes();
        v.extend(core::iter::repeat_n(fill, len));
        v
    }

    #[test]
    fn pbm_black_and_white() {
        let fb = Framebuffer::from_pbm(&pbm(WIDTH, HEIGHT, 0xFF, BYTES), false).unwrap();
        assert!(fb.is_black(0, 0) && fb.is_black(WIDTH - 1, HEIGHT - 1));
        let fb = Framebuffer::from_pbm(&pbm(WIDTH, HEIGHT, 0x00, BYTES), false).unwrap();
        assert!(!fb.is_black(0, 0));
    }

    #[test]
    fn pbm_first_pixel_and_rotation() {
        let mut data = pbm(WIDTH, HEIGHT, 0, BYTES);
        let first = data.len() - BYTES;
        data[first] = 0x80; // Pixel (0,0) schwarz
        let fb = Framebuffer::from_pbm(&data, false).unwrap();
        assert!(fb.is_black(0, 0) && !fb.is_black(1, 0));
        let fb = Framebuffer::from_pbm(&data, true).unwrap();
        assert!(fb.is_black(WIDTH - 1, HEIGHT - 1) && !fb.is_black(0, 0));
    }

    #[test]
    fn rotation_twice_is_the_original() {
        // Ein Pixel abseits der Diagonale deckt vertauschte Breite und Höhe auf.
        let mut data = pbm(WIDTH, HEIGHT, 0, BYTES);
        let first = data.len() - BYTES;
        data[first + 200 * ROW_BYTES + 1] = 0x40; // Pixel (9, 200)
        let fb = Framebuffer::from_pbm(&data, true).unwrap();
        assert!(fb.is_black(WIDTH - 1 - 9, HEIGHT - 1 - 200));
        let mut back = format!("P4 {WIDTH} {HEIGHT}\n").into_bytes();
        back.extend_from_slice(fb.as_bytes());
        let twice = Framebuffer::from_pbm(&back, true).unwrap();
        assert_eq!(twice.as_bytes()[..], data[first..]);
    }

    #[test]
    fn pbm_rejects_wrong_input() {
        assert_eq!(
            Framebuffer::from_pbm(b"P5\n128 296\n", false),
            Err(PbmError::Header)
        );
        assert_eq!(Framebuffer::from_pbm(b"", false), Err(PbmError::Header));
        assert_eq!(
            Framebuffer::from_pbm(&pbm(100, 100, 0, 1250), false),
            Err(PbmError::Size(100, 100))
        );
        assert_eq!(
            Framebuffer::from_pbm(&pbm(WIDTH, HEIGHT, 0, BYTES - 1), false),
            Err(PbmError::Short)
        );
    }

    #[test]
    fn pixel_layout_msb_first() {
        let mut fb = Framebuffer::new(false);
        Pixel(Point::new(0, 0), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        Pixel(Point::new(9, 1), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        assert_eq!(fb.as_bytes()[0], 0x80);
        assert_eq!(fb.as_bytes()[ROW_BYTES + 1], 0x40);
        assert!(fb.is_black(9, 1));
    }

    #[test]
    fn rotation_maps_corner_to_corner() {
        let mut fb = Framebuffer::new(true);
        Pixel(Point::new(0, 0), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        assert!(fb.is_black(WIDTH - 1, HEIGHT - 1));
        assert!(!fb.is_black(0, 0));
    }

    #[test]
    fn out_of_bounds_is_ignored() {
        let mut fb = Framebuffer::new(false);
        Pixel(Point::new(-1, 5), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        Pixel(Point::new(WIDTH as i32, 5), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        assert_eq!(fb, Framebuffer::new(false));
    }

    #[test]
    fn changed_area_is_byte_aligned() {
        let a = Framebuffer::new(false);
        let mut b = a.clone();
        assert_eq!(a.changed_area(&b), None);
        Rectangle::new(Point::new(10, 20), Size::new(3, 4))
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
            .draw(&mut b)
            .unwrap();
        assert_eq!(
            a.changed_area(&b),
            Some(Area {
                x: 8,
                y: 20,
                width: 8,
                height: 4
            })
        );
    }
}
