//! Gemeinsamer I²C-Bus (GPIO47 SDA, GPIO48 SCL, 100 kHz): PCF85063 (Uhr), SHTC3
//! (Temperatur) und ES8311 (Codec) hängen am selben Bus, mehrere Tasks greifen zu.

use std::sync::{Arc, Mutex};

use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{Gpio42, Gpio47, Gpio48, Pin, PinDriver};
use esp_idf_svc::hal::i2c::{I2C0, I2cConfig, I2cDriver};
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::sys::EspError;

use crate::{board, expect_pin};

/// Geteilter Bus.
pub type Bus = Arc<Mutex<I2cDriver<'static>>>;

/// Öffnet den Treiber, prüft vorher die Pins gegen `board.rs`.
///
/// Schaltet zuerst den Audioteil ein (GPIO42 LOW) und lässt ihn an: Ohne Strom zieht er SDA
/// und SCL auf LOW, dann antwortet kein Teilnehmer (gemessen 23.12.2026).
pub fn open_driver(
    i2c0: I2C0<'static>,
    sda: Gpio47<'static>,
    scl: Gpio48<'static>,
    audio_power: Gpio42<'static>,
) -> Result<I2cDriver<'static>, EspError> {
    expect_pin("I2C SDA", sda.pin(), board::I2C_SDA)?;
    expect_pin("I2C SCL", scl.pin(), board::I2C_SCL)?;
    let mut power = PinDriver::output(audio_power)?;
    power.set_low()?;
    // Drop setzt den Pin zurück und legt damit den Bus still.
    core::mem::forget(power);
    FreeRtos::delay_ms(10);
    I2cDriver::new(i2c0, sda, scl, &I2cConfig::new().baudrate(100.kHz().into()))
}

/// Öffnet den geteilten Bus.
pub fn open(
    i2c0: I2C0<'static>,
    sda: Gpio47<'static>,
    scl: Gpio48<'static>,
    audio_power: Gpio42<'static>,
) -> Result<Bus, EspError> {
    Ok(Arc::new(Mutex::new(open_driver(
        i2c0,
        sda,
        scl,
        audio_power,
    )?)))
}

/// Führt `f` mit exklusivem Zugriff auf den Bus aus. Ein vergifteter Mutex (Task
/// abgestürzt) wird übernommen: der Bus selbst bleibt benutzbar.
pub fn with<R>(bus: &Bus, f: impl FnOnce(&mut I2cDriver<'static>) -> R) -> R {
    let mut guard = bus
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(&mut guard)
}
