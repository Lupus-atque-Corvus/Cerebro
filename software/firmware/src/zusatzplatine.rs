//! Zusatzplatine (Hardware Rev K): Erkennung und Vibration über den Haptik-Treiber
//! DRV2605L an I²C. Ohne Zusatzplatine antwortet niemand auf 0x5A; die Firmware läuft
//! dann wie auf dem unmodifizierten Board, ohne Motor.
//!
//! Die Registerfolgen und die Sperre während einer Aufnahme stehen in
//! `cerebro_core::haptics`.

use cerebro_core::haptics::{ADDRESS, DEVICE_ID, Haptics, Reg, RegisterBus, UNCALIBRATED};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::nvs::{EspNvs, NvsDefault};
use esp_idf_svc::sys::EspError;
use log::{info, warn};

use crate::bus::{self, Bus};

const TIMEOUT: u32 = 100;
/// Ergebnis der Auto-Kalibrierung in NVS (3 Byte).
const CALIBRATION_KEY: &str = "haptik_kal";

/// Der DRV2605L am geteilten Bus.
struct Chip(Bus);

impl RegisterBus for Chip {
    type Error = EspError;

    fn read(&mut self, reg: Reg) -> Result<u8, EspError> {
        let mut value = [0u8; 1];
        bus::with(&self.0, |i2c| {
            i2c.write_read(ADDRESS, &[reg as u8], &mut value, TIMEOUT)
        })?;
        Ok(value[0])
    }

    fn write(&mut self, reg: Reg, value: u8) -> Result<(), EspError> {
        bus::with(&self.0, |i2c| {
            i2c.write(ADDRESS, &[reg as u8, value], TIMEOUT)
        })
    }
}

/// Prüft, ob die Zusatzplatine steckt: Der DRV2605L muss antworten und sich mit
/// seiner Geräte-ID melden.
pub fn detect(bus: &Bus) -> bool {
    match Chip(bus.clone()).read(Reg::Status) {
        Ok(status) if status >> 5 == DEVICE_ID => {
            info!("Zusatzplatine: erkannt (DRV2605L an 0x5A)");
            true
        }
        Ok(status) => {
            info!(
                "Zusatzplatine: 0x5A antwortet, aber Geräte-ID {} statt {DEVICE_ID}",
                status >> 5
            );
            false
        }
        Err(_) => {
            info!("Zusatzplatine: keine (0x5A antwortet nicht)");
            false
        }
    }
}

/// Vibration der Zusatzplatine. Fehler am Bus stehen einmal im Log, nicht bei jeder Abfrage.
pub struct Vibration {
    chip: Chip,
    haptics: Haptics,
    failed: bool,
}

impl Vibration {
    /// Stellt den Treiber ein, mit der gespeicherten Kalibrierung.
    pub fn open(bus: &Bus, settings: &EspNvs<NvsDefault>) -> Result<Self, EspError> {
        let mut buf = UNCALIBRATED;
        let calibration = match settings.get_blob(CALIBRATION_KEY, &mut buf) {
            Ok(Some(&[comp, bemf, gain])) => {
                info!("Haptik: Kalibrierung {comp:#04x} {bemf:#04x} {gain}");
                [comp, bemf, gain]
            }
            _ => {
                warn!("Haptik: nicht kalibriert, einmal `haptik kalibrieren` in der Konsole");
                UNCALIBRATED
            }
        };
        let mut chip = Chip(bus.clone());
        let haptics = Haptics::init(&mut chip, calibration)?;
        Ok(Self {
            chip,
            haptics,
            failed: false,
        })
    }

    /// Motor an oder aus; alle paar Millisekunden aufrufen.
    pub fn poll(&mut self, motor: bool, now_ms: u32) {
        let result = self.haptics.poll(&mut self.chip, motor, now_ms);
        self.report(result);
    }

    /// Sperrt den Motor während einer Aufnahme.
    pub fn set_recording(&mut self, recording: bool) {
        let result = self.haptics.set_recording(&mut self.chip, recording);
        self.report(result);
    }

    /// Hält den Motor sofort an.
    pub fn stop(&mut self) {
        let result = self.haptics.standby(&mut self.chip);
        self.report(result);
    }

    /// Auto-Kalibrierung mit eingebautem Motor; blockiert bis zu 1 s und vibriert dabei.
    pub fn calibrate(&mut self, settings: &EspNvs<NvsDefault>) {
        match self.haptics.calibrate(&mut self.chip, FreeRtos::delay_ms) {
            Ok(values) => match settings.set_blob(CALIBRATION_KEY, &values) {
                Ok(()) => info!("Haptik: kalibriert und gespeichert: {values:02x?}"),
                Err(err) => {
                    warn!("Haptik: kalibriert {values:02x?}, aber nicht gespeichert: {err}");
                }
            },
            Err(err) => warn!("Haptik: Kalibrierung gescheitert, alte Werte gelten: {err:?}"),
        }
    }

    fn report(&mut self, result: Result<(), EspError>) {
        if let Err(err) = &result
            && !self.failed
        {
            warn!("Haptik: DRV2605L antwortet nicht: {err}");
        }
        self.failed = result.is_err();
    }
}
