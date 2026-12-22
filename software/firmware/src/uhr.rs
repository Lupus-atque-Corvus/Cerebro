//! Uhr PCF85063 am I²C-Bus (Umrechnung der Register in `cerebro_core::rtc`).

use cerebro_core::rtc::{self, ADDRESS, CLOCK_SYNCED, DateTime, REG_RAM};
use esp_idf_svc::hal::i2c::I2cDriver;
use log::{info, warn};

const TIMEOUT: u32 = 100;

/// Bauzeitpunkt der Firmware in Ortszeit; die Uhr geht nie davor.
fn build_time() -> Option<DateTime> {
    rtc::from_unix_berlin(env!("CEREBRO_BUILD_UNIX").parse().ok()?)
}

/// Liest die Uhr; `None` bei Bus-Fehler oder ungültiger Zeit (Oszillator war gestoppt).
pub fn read(i2c: &mut I2cDriver<'_>) -> Option<DateTime> {
    read_checked(i2c).map(|(now, _)| now)
}

/// Wie [`read`], dazu ob ein Zeitserver die Uhr gestellt hat ([`CLOCK_SYNCED`]).
pub fn read_checked(i2c: &mut I2cDriver<'_>) -> Option<(DateTime, bool)> {
    let mut raw = [0u8; 8];
    i2c.write_read(ADDRESS, &[REG_RAM], &mut raw, TIMEOUT)
        .ok()?;
    let [origin, time @ ..] = raw;
    Some((rtc::decode(time)?, origin == CLOCK_SYNCED))
}

/// Stellt die Uhr; `synced`, wenn die Zeit von einem Zeitserver kommt.
fn set(i2c: &mut I2cDriver<'_>, dt: &DateTime, synced: bool) -> bool {
    let mut buf = [0u8; 9];
    buf[0] = REG_RAM;
    buf[1] = if synced { CLOCK_SYNCED } else { 0 };
    buf[2..].copy_from_slice(&rtc::encode(dt));
    i2c.write(ADDRESS, &buf, TIMEOUT).is_ok()
}

/// EXT_TEST (Bit 7) und STOP (Bit 5) in Control_1 müssen 0 sein, sonst zählt die Uhr nicht
/// vom Quarz. Am Board stand EXT_TEST beim ersten Lesen auf 1 (gemessen 18.12.2026,
/// Control_1 = 0x80, Uhr stand still); die übrigen Bits (CAP_SEL, 12/24 h) bleiben.
fn start_oscillator(i2c: &mut I2cDriver<'_>) {
    const EXT_TEST_AND_STOP: u8 = 0b1010_0000;
    let mut ctrl = [0u8];
    if i2c
        .write_read(ADDRESS, &[0x00], &mut ctrl, TIMEOUT)
        .is_err()
    {
        warn!("Uhr: Control_1 nicht lesbar");
        return;
    }
    if ctrl[0] & EXT_TEST_AND_STOP != 0 {
        let fixed = ctrl[0] & !EXT_TEST_AND_STOP;
        let ok = i2c.write(ADDRESS, &[0x00, fixed], TIMEOUT).is_ok();
        info!(
            "Uhr: Control_1 war {:#04x}, jetzt {fixed:#04x}: {ok}",
            ctrl[0]
        );
    }
}

/// Holt die Zeit per SNTP (`pool.ntp.org`, Entscheidung Traum 20.12.2026) und stellt damit
/// Systemzeit und Uhr. Das WLAN muss stehen. Ohne Antwort bleibt alles wie es war.
///
/// shortcut: Ein Server-Pool, höchstens 10 s Wartezeit, keine Plausibilitätsprüfung der
/// Antwort; aufrüsten, wenn eine falsche Zeit auffällt.
pub fn sync_network_time(bus: &crate::bus::Bus) -> bool {
    use esp_idf_svc::sntp::{EspSntp, SyncStatus};
    let sntp = match EspSntp::new_default() {
        Ok(s) => s,
        Err(err) => {
            warn!("Zeit: SNTP startet nicht: {err}");
            return false;
        }
    };
    for _ in 0..40 {
        if matches!(sntp.get_sync_status(), SyncStatus::Completed) {
            let unix = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let Some(now) = rtc::from_unix_berlin(unix) else {
                warn!("Zeit: Antwort außerhalb 2000 bis 2099");
                return false;
            };
            let ok = crate::bus::with(bus, |i2c| set(i2c, &now, true));
            info!(
                "Zeit: per SNTP gestellt auf {:02}:{:02}:{:02} {:02}.{:02}.{}, Uhr gestellt: {ok}",
                now.time.hour,
                now.time.minute,
                now.second,
                now.date.day,
                now.date.month,
                now.date.year
            );
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    warn!("Zeit: keine Antwort des Zeitservers");
    false
}

/// Stellt die Uhr auf den Bauzeitpunkt, wenn sie ungültig ist oder davor steht.
/// Bis der Host-Sync (F5) die Uhr stellt, ist das der beste bekannte Wert.
pub fn init(i2c: &mut I2cDriver<'_>) {
    start_oscillator(i2c);
    let Some(build) = build_time() else {
        warn!("Uhr: Bauzeitpunkt nicht lesbar");
        return;
    };
    match read_checked(i2c) {
        Some((now, synced)) if now.key() >= build.key() => info!(
            "Uhr: {:02}:{:02}:{:02} {:02}.{:02}.{}, per Zeitserver gestellt: {synced}",
            now.time.hour, now.time.minute, now.second, now.date.day, now.date.month, now.date.year
        ),
        other => {
            let ok = set(i2c, &build, false);
            info!("Uhr: war {other:?}, auf Bauzeitpunkt gestellt: {ok}");
        }
    }
}
