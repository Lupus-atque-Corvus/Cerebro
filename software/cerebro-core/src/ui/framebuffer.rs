//! Framebuffer mit 1 Bit je Pixel für das 200 × 200 große Panel.
//!
//! Gespeichert wird in Panel-Ausrichtung: Zeile für Zeile, je Zeile 25 Byte,
//! höchstwertiges Bit links. Ein gesetztes Bit ist schwarz
//! ([`BinaryColor::On`]), wie bei PBM. Die Drehung um 180° wirkt beim
//! Zeichnen; der Treiber sendet den Puffer immer unverändert.
//! Der Treiber des G-Panels wandelt beim Senden in 2 Bit je Pixel um.

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::{Dimensions, DrawTarget, OriginDimensions, Pixel, Size};
use embedded_graphics::primitives::Rectangle;

/// Breite des Panels in Pixel.
pub const WIDTH: u32 = 200;
/// Höhe des Panels in Pixel.
pub const HEIGHT: u32 = 200;
/// Bytes je Zeile.
pub const ROW_BYTES: usize = (WIDTH as usize).div_ceil(8);
/// Größe des Puffers in Byte (5000).
pub const BYTES: usize = ROW_BYTES * HEIGHT as usize;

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

/// 1-Bit-Puffer, 200 × 200.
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
                // contains() stellt sicher, dass beide Koordinaten in 0..200 liegen.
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

    #[test]
    fn size_is_5000_bytes() {
        assert_eq!(BYTES, 5000);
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
        assert!(fb.is_black(199, 199));
        assert!(!fb.is_black(0, 0));
    }

    #[test]
    fn out_of_bounds_is_ignored() {
        let mut fb = Framebuffer::new(false);
        Pixel(Point::new(-1, 5), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        Pixel(Point::new(200, 5), BinaryColor::On)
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
