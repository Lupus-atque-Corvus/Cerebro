//! OpenAI-Nutzung am Gerät (Spezifikation 11): lange Aufnahmen in Teile schneiden und
//! die Kosten schätzen. Reine Rechnung ohne Netz, damit sie auf dem PC testbar ist.
//!
//! shortcut: Preise stehen fest im Code (Stand 19.12.2026, Seite „Pricing“ von OpenAI) und
//! gelten nur für die Standardmodelle `gpt-transcribe` und `gpt-6-luna`; mit anderen
//! Modellnamen ist die Anzeige nur ein Anhaltswert. Aufrüsten, wenn OpenAI die Preise ändert.

use crate::recording::{BYTES_PER_SAMPLE, SAMPLE_RATE};

/// Länge eines Teils in Sekunden. Zehn Minuten ergeben 19,2 MB und bleiben unter der
/// Grenze von 25 MB je Datei.
pub const PART_SECONDS: u32 = 600;

/// Bytes Ton je Sekunde (16 kHz, 16 Bit, mono).
pub const BYTES_PER_SECOND: u32 = SAMPLE_RATE * BYTES_PER_SAMPLE;

/// Bytes Ton je Teil.
pub const PART_BYTES: u32 = PART_SECONDS * BYTES_PER_SECOND;

/// Transkription: 0,0045 USD je Minute, in Millionstel USD.
pub const STT_MICRO_USD_PER_MINUTE: u64 = 4_500;
/// Einordnung, Eingabe: 0,10 USD je 1 Mio. Token, in Millionstel USD je 1 Mio. Token.
pub const CHAT_IN_MICRO_USD_PER_MTOK: u64 = 100_000;
/// Einordnung, Ausgabe: 0,50 USD je 1 Mio. Token.
pub const CHAT_OUT_MICRO_USD_PER_MTOK: u64 = 500_000;

/// Anzahl der Teile für `data_len` Byte Ton (mindestens 1, damit auch Stille einen Aufruf bekommt).
#[must_use]
pub const fn part_count(data_len: u32) -> u32 {
    let n = data_len.div_ceil(PART_BYTES);
    if n == 0 { 1 } else { n }
}

/// Beginn und Länge von Teil `index` in Byte; die Länge ist immer ein Vielfaches der Sample-Größe.
#[must_use]
pub const fn part_range(data_len: u32, index: u32) -> (u32, u32) {
    let start = index * PART_BYTES;
    if start >= data_len {
        return (data_len, 0);
    }
    let len = data_len - start;
    let len = if len > PART_BYTES { PART_BYTES } else { len };
    (start, len - len % BYTES_PER_SAMPLE)
}

/// Geschätzte Kosten in Millionstel USD.
#[must_use]
pub const fn estimate_micro_usd(stt_seconds: u32, tokens_in: u32, tokens_out: u32) -> u64 {
    stt_seconds as u64 * STT_MICRO_USD_PER_MINUTE / 60
        + tokens_in as u64 * CHAT_IN_MICRO_USD_PER_MTOK / 1_000_000
        + tokens_out as u64 * CHAT_OUT_MICRO_USD_PER_MTOK / 1_000_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_long_audio_into_parts_below_25_mb() {
        const { assert!(PART_BYTES == 19_200_000) };
        const { assert!(PART_BYTES < 25 * 1024 * 1024) };
        assert_eq!(part_count(0), 1);
        assert_eq!(part_count(PART_BYTES), 1);
        assert_eq!(part_count(PART_BYTES + 2), 2);
        let len = PART_BYTES * 2 + 1_001;
        assert_eq!(part_count(len), 3);
        assert_eq!(part_range(len, 0), (0, PART_BYTES));
        assert_eq!(part_range(len, 2), (PART_BYTES * 2, 1_000)); // ungerade Byte fallen weg
        assert_eq!(part_range(len, 3), (len, 0));
        // Die Teile decken alles ab (bis auf das halbe Sample am Ende).
        let total: u32 = (0..part_count(len)).map(|i| part_range(len, i).1).sum();
        assert_eq!(total, len - 1);
    }

    #[test]
    fn estimates_cost_in_micro_usd() {
        assert_eq!(estimate_micro_usd(60, 0, 0), 4_500);
        assert_eq!(estimate_micro_usd(0, 1_000_000, 0), 100_000);
        assert_eq!(estimate_micro_usd(0, 0, 1_000_000), 500_000);
        // 10 Minuten, 2000 Token rein, 500 raus
        assert_eq!(estimate_micro_usd(600, 2_000, 500), 45_000 + 200 + 250);
        // Höchstwerte laufen nicht über.
        assert!(estimate_micro_usd(u32::MAX, u32::MAX, u32::MAX) > 0);
    }
}
