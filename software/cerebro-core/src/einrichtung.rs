//! Einrichtungsseite am Gerät: Formularfelder lesen und Eingaben prüfen.
//!
//! Das Gerät öffnet ein eigenes WLAN (WPA2) mit einer Seite für WLAN-Netze und den
//! OpenAI-Schlüssel (Spezifikation 11). Hier steht, was ohne Hardware prüfbar ist.

/// Adresse der Einrichtungsseite. Das ist die Standardadresse des WLAN-Zugangspunkts
/// von `esp-idf-svc` (192.168.71.1, nicht die 192.168.4.1 von ESP-IDF); die Firmware
/// prüft beim Start, dass sie stimmt.
pub const SETUP_URL: &str = "http://192.168.71.1";

/// Alphabet für das Passwort des Einrichtungs-WLANs: ohne `0 O 1 I l`, damit man es abliest.
const PASSWORD_ALPHABET: &[u8; 31] = b"abcdefghjkmnpqrstuvwxyz23456789";

/// Länge des Einrichtungspassworts (31^10, rund 50 Bit).
pub const PASSWORD_LEN: usize = 10;

/// Passwort aus Zufallsbytes.
///
/// shortcut: `% 31` verteilt nicht ganz gleich (8 Zeichen kommen mit 9/256 statt 8/256),
/// für ein 10-Minuten-WLAN unerheblich, bei längerer Laufzeit durch Verwerfen ersetzen.
#[must_use]
pub fn password(random: [u8; PASSWORD_LEN]) -> [u8; PASSWORD_LEN] {
    random.map(|b| PASSWORD_ALPHABET[usize::from(b) % PASSWORD_ALPHABET.len()])
}

/// Wert des Feldes `key` aus einem `application/x-www-form-urlencoded`-Körper, in `out`
/// dekodiert (`+` als Leerzeichen, `%XX`). `None`, wenn das Feld fehlt, `out` zu klein
/// oder das Ergebnis kein UTF-8 ist.
#[must_use]
pub fn form_value<'b>(body: &str, key: &str, out: &'b mut [u8]) -> Option<&'b str> {
    let raw = body
        .split('&')
        .find_map(|pair| pair.split_once('=').filter(|(k, _)| *k == key))?
        .1;
    let bytes = raw.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < bytes.len() {
        let byte = match bytes[i] {
            b'+' => b' ',
            b'%' => {
                let hex = raw.get(i + 1..i + 3)?;
                i += 2;
                u8::from_str_radix(hex, 16).ok()?
            }
            other => other,
        };
        *out.get_mut(n)? = byte;
        n += 1;
        i += 1;
    }
    core::str::from_utf8(&out[..n]).ok()
}

/// Sieht der Text wie ein OpenAI-Schlüssel aus (`sk-…`, Buchstaben, Ziffern, `-`, `_`)?
///
/// Prüft nur die Form, nicht, ob OpenAI ihn kennt.
#[must_use]
pub fn plausible_openai_key(key: &str) -> bool {
    (20..=200).contains(&key.len())
        && key.starts_with("sk-")
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// WLAN-Zugang: SSID 1 bis 32 Byte, Passwort leer (offenes Netz) oder 8 bis 63 Zeichen.
#[must_use]
pub fn valid_wifi(ssid: &str, password: &str) -> bool {
    (1..=32).contains(&ssid.len()) && (password.is_empty() || (8..=63).contains(&password.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_value_decodes_plus_and_percent() {
        let mut buf = [0u8; 64];
        let body = "n1_ssid=Mein+Netz&n1_pass=a%26b%3D%C3%A4&x=1";
        assert_eq!(form_value(body, "n1_ssid", &mut buf), Some("Mein Netz"));
        assert_eq!(form_value(body, "n1_pass", &mut buf), Some("a&b=ä"));
        assert_eq!(form_value(body, "x", &mut buf), Some("1"));
        assert_eq!(form_value(body, "fehlt", &mut buf), None);
    }

    #[test]
    fn form_value_rejects_bad_input() {
        let mut small = [0u8; 3];
        assert_eq!(form_value("a=abcd", "a", &mut small), None, "zu lang");
        let mut buf = [0u8; 16];
        assert_eq!(form_value("a=%zz", "a", &mut buf), None, "kein Hex");
        assert_eq!(form_value("a=%4", "a", &mut buf), None, "abgeschnitten");
        assert_eq!(form_value("a=%ff", "a", &mut buf), None, "kein UTF-8");
        assert_eq!(form_value("a=", "a", &mut buf), Some(""));
        // Ein Schlüssel, der nur Teil eines längeren Namens ist, zählt nicht.
        assert_eq!(form_value("xa=1", "a", &mut buf), None);
    }

    #[test]
    fn password_uses_only_readable_characters() {
        let all: [u8; PASSWORD_LEN] = core::array::from_fn(|i| (i * 25) as u8);
        for byte in password(all) {
            assert!(PASSWORD_ALPHABET.contains(&byte));
        }
        assert_eq!(password([0; PASSWORD_LEN]), [b'a'; PASSWORD_LEN]);
        assert_eq!(
            password([255; PASSWORD_LEN])[0],
            PASSWORD_ALPHABET[255 % 31]
        );
    }

    #[test]
    fn openai_key_shape() {
        assert!(plausible_openai_key("sk-proj-AbCdEf_123-4567890123456789"));
        assert!(!plausible_openai_key("sk-kurz"));
        assert!(!plausible_openai_key("pk-proj-AbCdEf_123-4567890123456789"));
        assert!(!plausible_openai_key("sk-proj-Ab Cd 12345678901234567890"));
        assert!(!plausible_openai_key(&format!("sk-{}", "a".repeat(200))));
    }

    #[test]
    fn wifi_limits() {
        assert!(valid_wifi("Netz", ""));
        assert!(valid_wifi("Netz", "12345678"));
        assert!(!valid_wifi("Netz", "1234567"));
        assert!(!valid_wifi("", "12345678"));
        assert!(!valid_wifi(&"x".repeat(33), "12345678"));
    }
}
