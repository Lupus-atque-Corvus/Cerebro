//! Text ohne `alloc`: Puffer fester Größe, Zeilenumbruch und Kürzen nach
//! Zeichenzahl (die Schriften sind Monospace).

use core::fmt;

/// Zeichenkette in einem Puffer fester Größe. Was nicht passt, wird an einer
/// Zeichengrenze abgeschnitten.
pub struct TextBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> TextBuf<N> {
    /// Leerer Puffer.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    /// Inhalt als `&str`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        // Es werden nur ganze Zeichen kopiert, der Inhalt ist immer gültiges UTF-8.
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    /// Hängt `s` an, soweit Platz ist.
    pub fn push_str(&mut self, s: &str) {
        for c in s.chars() {
            let mut tmp = [0u8; 4];
            let encoded = c.encode_utf8(&mut tmp).as_bytes();
            if self.len + encoded.len() > N {
                return;
            }
            self.buf[self.len..self.len + encoded.len()].copy_from_slice(encoded);
            self.len += encoded.len();
        }
    }
}

impl<const N: usize> Default for TextBuf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> fmt::Write for TextBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push_str(s);
        Ok(())
    }
}

/// Byte-Index nach `n` Zeichen, oder `s.len()`, wenn `s` kürzer ist.
fn byte_index_after_chars(s: &str, n: usize) -> usize {
    s.char_indices().nth(n).map_or(s.len(), |(i, _)| i)
}

/// Auslassungszeichen. ISO-8859-1 hat kein „…“, deshalb drei Punkte.
pub const ELLIPSIS: &str = "...";

/// Kürzt `s` auf höchstens `max_chars` Zeichen. Ist gekürzt worden, endet das
/// Ergebnis mit [`ELLIPSIS`], siehe [`ellipsize`].
#[must_use]
pub fn truncate<const N: usize>(s: &str, max_chars: usize) -> TextBuf<N> {
    if s.chars().count() <= max_chars {
        let mut out = TextBuf::new();
        out.push_str(s);
        out
    } else {
        ellipsize(s, max_chars)
    }
}

/// Hängt immer [`ELLIPSIS`] an und kürzt `s` so weit, dass alles in
/// `max_chars` Zeichen passt. Geschnitten wird bevorzugt an einem
/// Leerzeichen, solange dabei höchstens die Hälfte des Platzes verloren geht;
/// Satzzeichen am Schnitt entfallen, damit keine vier Punkte entstehen.
/// Bei höchstens drei Zeichen Platz wird ohne Auslassungszeichen hart gekürzt.
#[must_use]
pub fn ellipsize<const N: usize>(s: &str, max_chars: usize) -> TextBuf<N> {
    let mut out = TextBuf::new();
    let dots = ELLIPSIS.len();
    if max_chars <= dots {
        out.push_str(&s[..byte_index_after_chars(s, max_chars)]);
        return out;
    }
    let keep = max_chars - dots;
    let head = &s[..byte_index_after_chars(s, keep)];
    let at_word_end = head.len() == s.len() || s[head.len()..].starts_with(' ');
    let cut = if at_word_end {
        head
    } else {
        match head.rfind(' ') {
            Some(i) if head[..i].chars().count() * 2 >= keep => &head[..i],
            _ => head,
        }
    };
    out.push_str(cut.trim_end_matches([' ', '.', ',', ';', ':', '-']));
    out.push_str(ELLIPSIS);
    out
}

/// Zeilen von höchstens `max_chars` Zeichen, umbrochen an Leerzeichen.
/// Wörter, die allein zu lang sind, werden hart getrennt.
pub struct Wrap<'a> {
    rest: &'a str,
    max_chars: usize,
}

/// Bricht `s` in Zeilen von höchstens `max_chars` Zeichen um.
#[must_use]
pub fn wrap(s: &str, max_chars: usize) -> Wrap<'_> {
    Wrap {
        rest: s.trim(),
        max_chars: max_chars.max(1),
    }
}

impl<'a> Iterator for Wrap<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest.trim_start();
        if rest.is_empty() {
            return None;
        }
        // Zeilenumbruch im Text hat Vorrang.
        let line_end = rest.find('\n').unwrap_or(rest.len());
        let candidate = &rest[..line_end];
        if candidate.chars().count() <= self.max_chars {
            self.rest = &rest[line_end..];
            return Some(candidate.trim_end());
        }
        let limit = byte_index_after_chars(candidate, self.max_chars);
        // Letztes Leerzeichen bis einschließlich des Zeichens direkt nach der
        // Grenze; die Zeile davor hat dann höchstens `max_chars` Zeichen.
        let search_end = byte_index_after_chars(candidate, self.max_chars + 1);
        let split = candidate[..search_end].rfind(' ').filter(|&i| i > 0);
        match split {
            Some(i) => {
                self.rest = &rest[i + 1..];
                Some(candidate[..i].trim_end())
            }
            None => {
                self.rest = &rest[limit..];
                Some(&candidate[..limit])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::fmt::Write;

    #[test]
    fn textbuf_cuts_at_char_boundary() {
        let mut b = TextBuf::<5>::new();
        b.push_str("Grüße");
        // „ü“ und „ß“ haben je 2 Byte: G r ü ß = 6 Byte, passt nicht ganz.
        assert_eq!(b.as_str(), "Grü");
        let mut c = TextBuf::<16>::new();
        write!(c, "{} kB", 42).unwrap();
        assert_eq!(c.as_str(), "42 kB");
    }

    #[test]
    fn truncate_marks_cut() {
        assert_eq!(
            truncate::<32>("Einkaufsliste", 20).as_str(),
            "Einkaufsliste"
        );
        assert_eq!(truncate::<32>("Einkaufsliste", 8).as_str(), "Einka...");
        // Schnitt an der Wortgrenze statt mitten im Wort („Müll.“).
        assert_eq!(
            truncate::<32>("Rückruf Herr Müller", 17).as_str(),
            "Rückruf Herr..."
        );
        assert_eq!(
            truncate::<32>("Idee für Projekt Gewächshaus", 20).as_str(),
            "Idee für Projekt..."
        );
        // Wortgrenze nur, wenn höchstens die Hälfte verloren geht.
        assert_eq!(
            truncate::<32>("Zu Steuererklärung", 12).as_str(),
            "Zu Steuer..."
        );
        assert_eq!(truncate::<32>("Einkaufsliste", 3).as_str(), "Ein");
        assert_eq!(truncate::<32>("Einkaufsliste", 0).as_str(), "");
    }

    #[test]
    fn ellipsize_always_marks_and_never_doubles_dots() {
        assert_eq!(ellipsize::<32>("Satz.", 20).as_str(), "Satz...");
        assert_eq!(
            ellipsize::<32>("Fahrrad. Im Labor", 11).as_str(),
            "Fahrrad..."
        );
        assert_eq!(ellipsize::<32>("äöüäöü", 5).as_str(), "äö...");
        for max in 0..12 {
            let out = ellipsize::<32>("Heute drei Termine", max);
            assert!(
                out.as_str().chars().count() <= max,
                "{max}: {}",
                out.as_str()
            );
        }
    }

    #[test]
    fn wrap_at_spaces() {
        let lines: Vec<&str> = wrap("Heute drei Termine und zwei offene Aufgaben", 16).collect();
        assert_eq!(lines, ["Heute drei", "Termine und zwei", "offene Aufgaben"]);
    }

    #[test]
    fn wrap_splits_long_words_and_keeps_newlines() {
        let lines: Vec<&str> = wrap("Donaudampfschifffahrt\nkurz", 8).collect();
        assert_eq!(lines, ["Donaudam", "pfschiff", "fahrt", "kurz"]);
    }

    #[test]
    fn wrap_counts_chars_not_bytes() {
        let lines: Vec<&str> = wrap("äöü äöü", 3).collect();
        assert_eq!(lines, ["äöü", "äöü"]);
    }
}
