//! Zusatzplatine Rev J (`hardware/rev-j/README.md`): Erkennung über den
//! Haptik-Treiber DRV2605L an I²C. Ohne Zusatzplatine antwortet niemand auf
//! 0x5A; die Firmware läuft dann wie auf dem unmodifizierten Board.

use cerebro_core::ui::framebuffer::Rotation;
use log::info;

use crate::bus::{self, Bus};

/// I²C-Adresse des DRV2605L (fest, Datenblatt TI).
const DRV2605L_ADDR: u8 = 0x5A;
/// Register 0x00 (STATUS): Bits 7 bis 5 sind die Geräte-ID, 7 = DRV2605L.
const STATUS_REG: u8 = 0x00;
const DEVICE_ID_DRV2605L: u8 = 7;
const TIMEOUT: u32 = 100;

/// Drehung im Querformat von Rev J: J1-Kante oben, USB-C links. Abgeleitet aus der
/// Hochformat-Lage (Rev H: USB-C unten, Drehung 0°), das Gerät ist um 90° im
/// Uhrzeigersinn gedreht, der Inhalt also um 270°.
// shortcut: Richtung nur hergeleitet, am S/W-Board mit Zusatzplatine prüfen (H7).
pub const ROTATION: Rotation = Rotation::Deg270;

/// Prüft, ob die Zusatzplatine steckt: Der DRV2605L muss antworten und sich mit
/// seiner Geräte-ID melden.
pub fn detect(bus: &Bus) -> bool {
    let mut status = [0u8; 1];
    let read = bus::with(bus, |i2c| {
        i2c.write_read(DRV2605L_ADDR, &[STATUS_REG], &mut status, TIMEOUT)
    });
    match read {
        Ok(()) if status[0] >> 5 == DEVICE_ID_DRV2605L => {
            info!("Zusatzplatine: erkannt (DRV2605L an 0x5A)");
            true
        }
        Ok(()) => {
            info!(
                "Zusatzplatine: 0x5A antwortet, aber Geräte-ID {} statt {DEVICE_ID_DRV2605L}",
                status[0] >> 5
            );
            false
        }
        Err(_) => {
            info!("Zusatzplatine: keine (0x5A antwortet nicht)");
            false
        }
    }
}
