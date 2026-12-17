//! Akkuspannung aus der Messung an GPIO4.
//!
//! Der Akku hängt über einen Spannungsteiler 200 kΩ / 200 kΩ am ADC-Pin
//! (Spezifikation 9, Waveshare-Schaltplan). Der ADC misst also die halbe
//! Akkuspannung.

/// Widerstand zwischen Akku (VBAT) und ADC-Pin in Ohm.
pub const DIVIDER_TOP_OHM: u32 = 200_000;

/// Widerstand zwischen ADC-Pin und Masse in Ohm.
pub const DIVIDER_BOTTOM_OHM: u32 = 200_000;

/// Rechnet die am ADC-Pin gemessene Spannung (mV) in die Akkuspannung (mV) um.
///
/// `U_akku = U_adc · (R_oben + R_unten) / R_unten`, bei 200 kΩ / 200 kΩ also
/// `U_adc · 2`. Ergebnisse über `u32::MAX` werden begrenzt.
#[must_use]
pub const fn battery_mv(adc_mv: u32) -> u32 {
    let total_ohm = DIVIDER_TOP_OHM as u64 + DIVIDER_BOTTOM_OHM as u64;
    // Rechnung in u64, damit auch unsinnig große Messwerte nicht überlaufen.
    let mv = adc_mv as u64 * total_ohm / DIVIDER_BOTTOM_OHM as u64;
    if mv > u32::MAX as u64 {
        u32::MAX
    } else {
        mv as u32
    }
}

/// Gerundeter Mittelwert mehrerer ADC-Messungen in mV.
///
/// Liefert `None` für eine leere Liste.
#[must_use]
pub fn mean_mv(samples: &[u16]) -> Option<u16> {
    let count = u64::try_from(samples.len()).ok().filter(|&n| n > 0)?;
    let sum: u64 = samples.iter().map(|&mv| u64::from(mv)).sum();
    // Der Mittelwert von u16-Werten passt immer in u16.
    u16::try_from((sum + count / 2) / count).ok()
}

/// Entladekurve einer Li-Ion-Zelle (1S) im Ruhezustand: (mV, Prozent).
///
/// Annahme: allgemeine Kurve für Li-Ion/LiPo, nicht am verbauten Akku
/// gemessen. F8 (Akkuwarnung) kalibriert sie mit einer Entladung am Board.
const DISCHARGE_CURVE: [(u32, u8); 12] = [
    (3_270, 0),
    (3_610, 5),
    (3_690, 10),
    (3_730, 20),
    (3_770, 30),
    (3_800, 40),
    (3_840, 50),
    (3_870, 60),
    (3_950, 70),
    (4_020, 80),
    (4_110, 90),
    (4_200, 100),
];

/// Unter dieser Spannung gilt: kein Akku angeschlossen, der Pin schwebt.
const NO_BATTERY_BELOW_MV: u32 = 2_500;

/// Akkustand in Prozent (in 5er-Schritten) aus der Akkuspannung in mV.
///
/// `None`, wenn kein Akku erkannt wird. Über 4,2 V zeigt es 100.
#[must_use]
pub fn battery_percent(mv: u32) -> Option<u8> {
    if mv < NO_BATTERY_BELOW_MV {
        return None;
    }
    let (last_mv, last_pct) = DISCHARGE_CURVE[DISCHARGE_CURVE.len() - 1];
    if mv >= last_mv {
        return Some(last_pct);
    }
    let mut prev = DISCHARGE_CURVE[0];
    if mv <= prev.0 {
        return Some(prev.1);
    }
    for &(next_mv, next_pct) in &DISCHARGE_CURVE[1..] {
        if mv <= next_mv {
            let span = next_mv - prev.0;
            let pct = u32::from(prev.1) + (mv - prev.0) * u32::from(next_pct - prev.1) / span;
            // Auf 5 % runden, damit Messrauschen die Anzeige nicht ständig ändert.
            return Some(u8::try_from((pct + 2) / 5 * 5).unwrap_or(100));
        }
        prev = (next_mv, next_pct);
    }
    Some(last_pct)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_without_battery_is_none() {
        assert_eq!(battery_percent(0), None);
        assert_eq!(battery_percent(2_499), None);
    }

    #[test]
    fn percent_follows_curve_in_steps_of_five() {
        assert_eq!(battery_percent(3_000), Some(0));
        assert_eq!(battery_percent(3_840), Some(50));
        assert_eq!(battery_percent(4_200), Some(100));
        assert_eq!(battery_percent(4_350), Some(100));
        // zwischen 3840 (50) und 3870 (60): 3855 -> 55
        assert_eq!(battery_percent(3_855), Some(55));
        for mv in (2_500..4_400).step_by(7) {
            assert_eq!(battery_percent(mv).unwrap() % 5, 0, "{mv} mV");
        }
    }

    #[test]
    fn percent_never_decreases_with_voltage() {
        let mut last = 0;
        for mv in 2_500..4_400 {
            let p = battery_percent(mv).unwrap();
            assert!(p >= last, "{mv} mV: {p} < {last}");
            last = p;
        }
    }

    #[test]
    fn divider_doubles_the_adc_voltage() {
        assert_eq!(battery_mv(0), 0);
        assert_eq!(battery_mv(1_850), 3_700);
        assert_eq!(battery_mv(2_100), 4_200);
    }

    #[test]
    fn battery_mv_saturates_instead_of_overflowing() {
        assert_eq!(battery_mv(u32::MAX), u32::MAX);
        assert_eq!(battery_mv(u32::MAX / 2), u32::MAX - 1);
    }

    #[test]
    fn mean_of_empty_list_is_none() {
        assert_eq!(mean_mv(&[]), None);
    }

    #[test]
    fn mean_rounds_to_nearest() {
        assert_eq!(mean_mv(&[1_000]), Some(1_000));
        assert_eq!(mean_mv(&[1_000, 1_001]), Some(1_001));
        assert_eq!(mean_mv(&[1_000, 1_000, 1_001]), Some(1_000));
    }

    #[test]
    fn mean_does_not_overflow_with_large_values() {
        let samples = [u16::MAX; 64];
        assert_eq!(mean_mv(&samples), Some(u16::MAX));
    }
}
