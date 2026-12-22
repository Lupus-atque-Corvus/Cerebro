//! Uhr PCF85063 (I²C 0x51, Spezifikation 5.2): Register umrechnen.
//!
//! Die Uhr hält Ortszeit. Sie läuft nach dem ersten Stellen weiter, solange
//! die Versorgung (Akku) hängt; das Stellen kommt mit dem Host-Sync (F5), bis
//! dahin aus dem Zeitstempel beim Bauen der Firmware.
//!
//! shortcut: Die Sommerzeit-Umstellung läuft nur beim Start (Startwert), nicht
//! mitlaufend; der Host-Sync (F5) stellt die Uhr danach regelmäßig.

use crate::ui::data::{Date, Time, Weekday};

/// I²C-Adresse des PCF85063.
pub const ADDRESS: u8 = 0x51;

/// Erstes Zeitregister (Sekunden); danach Minuten, Stunden, Tag, Wochentag, Monat, Jahr.
pub const REG_SECONDS: u8 = 0x04;

/// Freies Byte des PCF85063, direkt vor den Zeitregistern. Es verliert seinen Inhalt zusammen
/// mit der Zeit und merkt deshalb zuverlässig, woher sie kommt, siehe [`CLOCK_SYNCED`].
pub const REG_RAM: u8 = 0x03;

/// Wert in [`REG_RAM`], wenn ein Zeitserver die Uhr gestellt hat. Alles andere heißt: Die Uhr
/// läuft ab dem Bauzeitpunkt der Firmware oder ihre Herkunft ist unbekannt.
pub const CLOCK_SYNCED: u8 = 0xA5;

/// Datum und Uhrzeit mit Sekunden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateTime {
    /// Datum.
    pub date: Date,
    /// Stunde und Minute.
    pub time: Time,
    /// 0 bis 59.
    pub second: u8,
}

impl DateTime {
    /// Sortierschlüssel: früher heißt kleiner.
    #[must_use]
    pub fn key(&self) -> (u16, u8, u8, u8, u8, u8) {
        (
            self.date.year,
            self.date.month,
            self.date.day,
            self.time.hour,
            self.time.minute,
            self.second,
        )
    }
}

fn from_bcd(value: u8) -> Option<u8> {
    let (tens, ones) = (value >> 4, value & 0x0F);
    (tens < 10 && ones < 10).then_some(tens * 10 + ones)
}

fn to_bcd(value: u8) -> u8 {
    (value / 10) << 4 | (value % 10)
}

const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        _ => 28,
    }
}

/// Ob es den Tag im Kalender gibt (31.02. nicht, 29.02. nur im Schaltjahr).
#[must_use]
pub fn is_calendar_day(date: Date) -> bool {
    (1..=12).contains(&date.month) && (1..=days_in_month(date.year, date.month)).contains(&date.day)
}

/// Der Tag nach `date`.
#[must_use]
pub fn next_day(date: Date) -> Date {
    if date.day < days_in_month(date.year, date.month) {
        Date::new(date.year, date.month, date.day + 1)
    } else if date.month < 12 {
        Date::new(date.year, date.month + 1, 1)
    } else {
        Date::new(date.year + 1, 1, 1)
    }
}

/// Liest die sieben Zeitregister (ab [`REG_SECONDS`]).
///
/// `None`, wenn das Oszillator-Stopp-Bit (OS, Bit 7 der Sekunden) gesetzt ist,
/// also die Zeit nach einem Stromausfall nicht stimmt, oder wenn ein Wert
/// ungültig ist.
#[must_use]
pub fn decode(raw: [u8; 7]) -> Option<DateTime> {
    if raw[0] & 0x80 != 0 {
        return None;
    }
    let second = from_bcd(raw[0] & 0x7F)?;
    let minute = from_bcd(raw[1] & 0x7F)?;
    let hour = from_bcd(raw[2] & 0x3F)?; // 24-Stunden-Betrieb (Reset-Wert)
    let day = from_bcd(raw[3] & 0x3F)?;
    let month = from_bcd(raw[5] & 0x1F)?;
    let year = 2000 + u16::from(from_bcd(raw[6])?);
    let date = Date::new(year, month, day);
    let valid = second < 60 && minute < 60 && hour < 24 && is_calendar_day(date);
    valid.then_some(DateTime {
        date,
        time: Time::new(hour, minute),
        second,
    })
}

/// Register zum Stellen der Uhr; Sekunden-Bit 7 ist 0 und löscht damit OS.
#[must_use]
pub fn encode(dt: &DateTime) -> [u8; 7] {
    let weekday = match dt.date.weekday() {
        Weekday::Sunday => 0,
        Weekday::Monday => 1,
        Weekday::Tuesday => 2,
        Weekday::Wednesday => 3,
        Weekday::Thursday => 4,
        Weekday::Friday => 5,
        Weekday::Saturday => 6,
    };
    [
        to_bcd(dt.second),
        to_bcd(dt.time.minute),
        to_bcd(dt.time.hour),
        to_bcd(dt.date.day),
        weekday,
        to_bcd(dt.date.month),
        to_bcd(u8::try_from(dt.date.year.saturating_sub(2000)).unwrap_or(99)),
    ]
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // Algorithmus von Howard Hinnant (gemeinfrei).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = u8::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u8::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Unix-Sekunden der letzten Sonntag-01:00-UTC-Umstellung eines Monats (März oder Oktober).
fn last_sunday_switch(year: i64, month: u8) -> i64 {
    let last = days_from_civil(year, i64::from(month), 31);
    // 1.1.1970 war ein Donnerstag: (Tage + 4) % 7 == 0 heißt Sonntag.
    let back = (last + 4).rem_euclid(7);
    (last - back) * 86_400 + 3_600
}

/// Abstand der deutschen Ortszeit zu UTC in Minuten (60 oder 120) für eine
/// Ortszeit, etwa für `+01:00` in den Metadaten. In der doppelten Stunde beim
/// Zurückstellen im Oktober gilt die Sommerzeit.
#[must_use]
pub fn berlin_offset_min(local: &DateTime) -> i16 {
    let day = days_from_civil(
        i64::from(local.date.year),
        i64::from(local.date.month),
        i64::from(local.date.day),
    );
    let secs = i64::from(local.time.hour) * 3_600
        + i64::from(local.time.minute) * 60
        + i64::from(local.second);
    // Ortszeit wie UTC gezählt; die Umstellung liegt um 01:00 UTC = 02:00 MEZ bzw. 03:00 MESZ.
    let local_s = day * 86_400 + secs;
    let year = i64::from(local.date.year);
    let from = last_sunday_switch(year, 3) + 3_600;
    let to = last_sunday_switch(year, 10) + 7_200;
    if (from..to).contains(&local_s) {
        120
    } else {
        60
    }
}

/// Unix-Sekunden aus deutscher Ortszeit (Gegenstück zu [`from_unix_berlin`]). Das Gerät stellt
/// damit die Systemzeit, die TLS für die Prüfung der Zertifikate braucht.
#[must_use]
pub fn to_unix_berlin(local: &DateTime) -> i64 {
    let day = days_from_civil(
        i64::from(local.date.year),
        i64::from(local.date.month),
        i64::from(local.date.day),
    );
    let secs = i64::from(local.time.hour) * 3_600
        + i64::from(local.time.minute) * 60
        + i64::from(local.second);
    day * 86_400 + secs - i64::from(berlin_offset_min(local)) * 60
}

/// Ortszeit in Deutschland (MEZ/MESZ, Umstellung letzter Sonntag im März und
/// Oktober um 01:00 UTC) aus Unix-Sekunden. Nur für den Startwert der Uhr.
#[must_use]
pub fn from_unix_berlin(unix: u64) -> Option<DateTime> {
    let utc = i64::try_from(unix).ok()?;
    let (year, ..) = civil_from_days(utc.div_euclid(86_400));
    let summer = (last_sunday_switch(year, 3)..last_sunday_switch(year, 10)).contains(&utc);
    let local = utc + if summer { 7_200 } else { 3_600 };
    let (year, month, day) = civil_from_days(local.div_euclid(86_400));
    let secs = local.rem_euclid(86_400);
    let dt = DateTime {
        date: Date::new(u16::try_from(year).ok()?, month, day),
        time: Time::new(
            u8::try_from(secs / 3_600).ok()?,
            u8::try_from(secs % 3_600 / 60).ok()?,
        ),
        second: u8::try_from(secs % 60).ok()?,
    };
    // Gleicher Wertebereich wie bei der Uhr (Jahre 2000 bis 2099).
    decode(encode(&dt))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_registers() {
        // 17.12.2026 (Donnerstag) 23:59:30
        let raw = [0x30, 0x59, 0x23, 0x17, 0x04, 0x12, 0x26];
        let dt = decode(raw).unwrap();
        assert_eq!(dt.date, Date::new(2026, 12, 17));
        assert_eq!(dt.time, Time::new(23, 59));
        assert_eq!(dt.second, 30);
    }

    #[test]
    fn oscillator_stop_flag_means_invalid() {
        assert_eq!(decode([0xB0, 0x59, 0x23, 0x17, 0x04, 0x12, 0x26]), None);
    }

    #[test]
    fn rejects_invalid_values() {
        assert_eq!(decode([0x61, 0x00, 0x00, 0x01, 0x00, 0x01, 0x26]), None); // Sekunde 61
        assert_eq!(decode([0x00, 0x0A, 0x00, 0x01, 0x00, 0x01, 0x26]), None); // BCD ungültig
        assert_eq!(decode([0x00, 0x00, 0x00, 0x31, 0x00, 0x04, 0x26]), None); // 31. April
        assert_eq!(decode([0x00, 0x00, 0x00, 0x29, 0x00, 0x02, 0x26]), None); // 29.2.2026
        assert!(decode([0x00, 0x00, 0x00, 0x29, 0x00, 0x02, 0x28]).is_some()); // 29.2.2028
    }

    #[test]
    fn next_day_crosses_months_and_years() {
        for (from, to) in [
            ((2026, 12, 21), (2026, 12, 22)),
            ((2026, 12, 31), (2027, 1, 1)),
            ((2027, 2, 28), (2027, 3, 1)),
            ((2028, 2, 28), (2028, 2, 29)),
        ] {
            let date = |(y, m, d)| Date::new(y, m, d);
            assert_eq!(next_day(date(from)), date(to));
        }
    }

    #[test]
    fn encode_roundtrips_and_sets_weekday() {
        let dt = from_unix_berlin(1_797_508_800 - 3_600 * 5 + 5 * 60 + 9).unwrap(); // 08:05:09
        let raw = encode(&dt);
        assert_eq!(raw, [0x09, 0x05, 0x08, 0x17, 4, 0x12, 0x26]);
        assert_eq!(decode(raw), Some(dt));
    }

    #[test]
    fn converts_unix_to_german_local_time() {
        let local = |unix| {
            let dt = from_unix_berlin(unix).unwrap();
            (
                dt.date.month,
                dt.date.day,
                dt.time.hour,
                dt.time.minute,
                dt.second,
            )
        };
        assert_eq!(local(1_797_508_800), (12, 17, 13, 0, 0)); // Winter: +1 h
        assert_eq!(local(1_782_907_200), (7, 1, 14, 0, 0)); // Sommer: +2 h
        assert_eq!(local(1_774_745_999), (3, 29, 1, 59, 59)); // eine Sekunde vor der Umstellung
        assert_eq!(local(1_774_746_000), (3, 29, 3, 0, 0)); // Umstellung 01:00 UTC
        assert_eq!(local(1_792_889_999), (10, 25, 2, 59, 59));
        assert_eq!(local(1_792_890_000), (10, 25, 2, 0, 0)); // zurück
        assert_eq!(local(1_798_759_800), (1, 1, 0, 30, 0)); // Jahreswechsel
    }

    #[test]
    fn offset_for_local_time() {
        let at = |unix| berlin_offset_min(&from_unix_berlin(unix).unwrap());
        assert_eq!(at(1_797_508_800), 60); // Winter
        assert_eq!(at(1_782_907_200), 120); // Sommer
        assert_eq!(at(1_774_745_999), 60); // Sekunde vor der Umstellung (01:59:59 MEZ)
        assert_eq!(at(1_774_746_000), 120); // 03:00 MESZ
        assert_eq!(at(1_792_889_999), 120); // 02:59:59 MESZ
        assert_eq!(at(1_792_890_000), 120); // 02:00 MEZ nach dem Zurückstellen: mehrdeutig, gilt als Sommerzeit
        assert_eq!(at(1_792_893_600), 60); // 03:00 MEZ
    }

    #[test]
    fn unix_roundtrips_through_local_time() {
        for unix in [
            1_797_508_800,
            1_782_907_200,
            1_774_745_999,
            1_774_746_000,
            1_798_759_800,
        ] {
            let local = from_unix_berlin(unix).unwrap();
            assert_eq!(to_unix_berlin(&local), i64::try_from(unix).unwrap());
        }
    }

    #[test]
    fn key_orders_by_time() {
        let a = from_unix_berlin(1_797_508_800).unwrap();
        let b = from_unix_berlin(1_798_759_800).unwrap();
        assert!(a.key() < b.key());
    }
}
