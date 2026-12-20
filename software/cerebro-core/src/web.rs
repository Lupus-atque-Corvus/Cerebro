//! Web-Ansicht am Gerät: PIN, Sitzungskennung und Prüfung von Aufnahme-Kennungen.
//!
//! Das Gerät öffnet auf Abruf einen Webserver im Heimnetz (Spezifikation 11). Hier steht,
//! was ohne Hardware prüfbar ist; Server und Karte liegen in der Firmware.

/// Stellen der PIN, die das Display zeigt.
pub const PIN_LEN: usize = 6;

/// Länge einer Sitzungskennung in Zeichen (16 Zufallsbyte als Hex).
pub const TOKEN_LEN: usize = 32;

/// PIN aus vier Zufallsbytes: sechs Ziffern, mit führenden Nullen.
///
/// shortcut: `% 1_000_000` verteilt nicht ganz gleich (Abweichung unter 0,03 %), für eine PIN
/// mit fünf Versuchen unerheblich.
#[must_use]
pub fn pin(random: [u8; 4]) -> [u8; PIN_LEN] {
    let mut n = u32::from_le_bytes(random) % 1_000_000;
    let mut out = [b'0'; PIN_LEN];
    for slot in out.iter_mut().rev() {
        *slot = b'0' + (n % 10) as u8;
        n /= 10;
    }
    out
}

/// Sitzungskennung aus 16 Zufallsbytes, hexadezimal.
#[must_use]
pub fn token(random: [u8; 16]) -> [u8; TOKEN_LEN] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; TOKEN_LEN];
    for (i, b) in random.iter().enumerate() {
        out[2 * i] = HEX[usize::from(b >> 4)];
        out[2 * i + 1] = HEX[usize::from(b & 15)];
    }
    out
}

/// Gleichheit ohne vorzeitigen Abbruch, damit die Laufzeit nichts über PIN oder Kennung verrät.
#[must_use]
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Sieht der Text wie eine Aufnahme-Kennung aus (`20261220-101500-ab12`)? Nur so aussehende
/// Kennungen dürfen zu einem Dateipfad werden.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 20
        && b[8] == b'-'
        && b[15] == b'-'
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[9..15].iter().all(u8::is_ascii_digit)
        && b[16..].iter().all(u8::is_ascii_hexdigit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_has_six_digits_with_leading_zeros() {
        assert_eq!(&pin(0u32.to_le_bytes()), b"000000");
        assert_eq!(&pin(1234u32.to_le_bytes()), b"001234");
        assert_eq!(&pin(999_999u32.to_le_bytes()), b"999999");
        assert_eq!(&pin(1_000_000u32.to_le_bytes()), b"000000");
        assert!(pin([255; 4]).iter().all(u8::is_ascii_digit));
    }

    #[test]
    fn token_is_lowercase_hex() {
        let t = token([0xab; 16]);
        assert_eq!(&t[..4], b"abab");
        assert_eq!(
            &token([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 255])[28..],
            b"0eff"
        );
    }

    #[test]
    fn constant_time_compare() {
        assert!(ct_eq(b"123456", b"123456"));
        assert!(!ct_eq(b"123456", b"123457"));
        assert!(!ct_eq(b"123456", b"12345"));
        assert!(ct_eq(b"", b""));
    }

    #[test]
    fn ids_must_look_like_recordings() {
        assert!(valid_id("20261220-101500-ab12"));
        assert!(valid_id("20261220-101500-AB1f"));
        assert!(!valid_id("20261220-101500-ab1"));
        assert!(!valid_id("20261220-101500-ab12x"));
        assert!(!valid_id("20261220_101500-ab12"));
        assert!(!valid_id("../../etc/passwd-----"));
        assert!(!valid_id("20261220-101500-zz12"));
        assert!(!valid_id("2026122a-101500-ab12"));
        // Nicht-ASCII gleicher Bytelänge darf nicht durchrutschen oder abstürzen.
        assert!(!valid_id("20261220-101500-ä12"));
    }
}
