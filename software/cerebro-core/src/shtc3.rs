//! Temperatur aus dem SHTC3 (I²C 0x70, Spezifikation 5.2).
//!
//! Der Sensor liefert je Messwert 2 Byte und eine CRC-8 (Polynom 0x31,
//! Startwert 0xFF).

/// I²C-Adresse des SHTC3.
pub const ADDRESS: u8 = 0x70;

/// CRC-8 nach Datenblatt SHTC3.
#[must_use]
pub fn crc8(data: &[u8]) -> u8 {
    data.iter().fold(0xFF, |mut crc, &byte| {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x31
            } else {
                crc << 1
            };
        }
        crc
    })
}

/// Temperatur in Hundertstel °C aus den ersten drei Byte einer Messung
/// (Temperatur zuerst): `T = -45 + 175 · raw / 65536`.
///
/// `None`, wenn die Prüfsumme nicht stimmt.
#[must_use]
pub fn temperature_centi_c(frame: [u8; 3]) -> Option<i32> {
    if crc8(&frame[..2]) != frame[2] {
        return None;
    }
    let raw = i32::from(u16::from_be_bytes([frame[0], frame[1]]));
    Some(-4500 + (17_500 * raw + 32_768) / 65_536)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_datasheet_example() {
        // Beispiel aus dem SHTC3-Datenblatt: 0xBEEF -> 0x92
        assert_eq!(crc8(&[0xBE, 0xEF]), 0x92);
    }

    #[test]
    fn converts_temperature() {
        // raw 0x6666 = 26214 -> 26,25 °C (-45 + 175 · 0,4)
        let crc = crc8(&[0x66, 0x66]);
        assert_eq!(temperature_centi_c([0x66, 0x66, crc]), Some(2500));
        let crc = crc8(&[0x00, 0x00]);
        assert_eq!(temperature_centi_c([0x00, 0x00, crc]), Some(-4500));
    }

    #[test]
    fn rejects_bad_crc() {
        assert_eq!(temperature_centi_c([0x66, 0x66, 0x00]), None);
    }
}
