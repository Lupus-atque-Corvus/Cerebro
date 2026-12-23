//! Hardware des E-Paper-Panels und des Temperatursensors (SHTC3), gemeinsam
//! für die Messreihe und den Anzeige-Task.

use std::time::Instant;

use cerebro_core::shtc3;
use cerebro_epd::{FRAME_BYTES, Port};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{
    AnyIOPin, AnyOutputPin, Gpio6, Gpio8, Gpio9, Gpio10, Gpio11, Gpio12, Gpio13, Gpio42, Gpio47,
    Gpio48, Input, Output, Pin, PinDriver, Pull,
};
use esp_idf_svc::hal::i2c::{I2C0, I2cDriver};
use esp_idf_svc::hal::spi::config::{Config as SpiConfig, DriverConfig};
use esp_idf_svc::hal::spi::{Dma, SPI2, SpiDeviceDriver, SpiDriver};
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::sys::EspError;
use log::error;

use crate::{board, expect_pin};

/// Hardware des Panels für den Treiber.
pub struct EpdPort<'d> {
    spi: SpiDeviceDriver<'d, SpiDriver<'d>>,
    /// Von Hand geführt, damit CS bei stromlosem Panel LOW liegt.
    cs: PinDriver<'d, Output>,
    dc: PinDriver<'d, Output>,
    rst: PinDriver<'d, Output>,
    power: PinDriver<'d, Output>,
    busy: PinDriver<'d, Input>,
    start: Instant,
}

impl EpdPort<'_> {
    fn write(&mut self, bytes: &[u8]) -> Result<(), EspError> {
        self.cs.set_low()?;
        let result = self.spi.write(bytes);
        self.cs.set_high()?;
        result
    }
}

impl Port for EpdPort<'_> {
    fn set_power(&mut self, on: bool) {
        // LOW = an. Pegel setzen kann nicht fehlschlagen, solange der Treiber lebt.
        if on {
            let _ = self.power.set_low();
            let _ = self.cs.set_high();
        } else {
            let _ = self.power.set_high();
            // Eingänge dürfen höchstens VCI + 0,5 V sehen (GDEY029T94 S. 9), sonst speisen sie
            // das stromlose Panel. SCLK (Modus 0) und SDI liegen im Leerlauf ohnehin LOW.
            let _ = self.rst.set_low();
            let _ = self.dc.set_low();
            let _ = self.cs.set_low();
        }
    }
    fn set_reset(&mut self, high: bool) {
        let _ = if high {
            self.rst.set_high()
        } else {
            self.rst.set_low()
        };
    }
    fn busy_high(&mut self) -> bool {
        self.busy.is_high()
    }
    fn command(&mut self, cmd: u8) {
        let _ = self.dc.set_low();
        if let Err(err) = self.write(&[cmd]) {
            error!("SPI-Fehler bei Befehl {cmd:#04x}: {err}");
        }
    }
    fn data(&mut self, data: &[u8]) {
        let _ = self.dc.set_high();
        if let Err(err) = self.write(data) {
            error!("SPI-Fehler bei {} Datenbyte: {err}", data.len());
        }
    }
    fn delay_ms(&mut self, ms: u32) {
        FreeRtos::delay_ms(ms);
    }
    fn now_ms(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// Liest die Temperatur des SHTC3 in Hundertstel °C.
pub fn read_temperature(i2c: &mut I2cDriver<'_>) -> Option<i32> {
    const TIMEOUT: u32 = 1000;
    let addr = shtc3::ADDRESS;
    i2c.write(addr, &[0x35, 0x17], TIMEOUT).ok()?; // Wakeup
    FreeRtos::delay_ms(2);
    // Messung, Temperatur zuerst, normaler Modus, ohne Clock-Stretching
    i2c.write(addr, &[0x78, 0x66], TIMEOUT).ok()?;
    FreeRtos::delay_ms(20);
    let mut buf = [0u8; 6];
    let read = i2c.read(addr, &mut buf, TIMEOUT);
    let _ = i2c.write(addr, &[0xB0, 0x98], TIMEOUT); // Sleep
    read.ok()?;
    shtc3::temperature_centi_c([buf[0], buf[1], buf[2]])
}

pub fn centi(value: i32) -> String {
    format!(
        "{}{}.{:02}",
        if value < 0 { "-" } else { "" },
        value.abs() / 100,
        value.abs() % 100
    )
}

/// Panel und Sensor, bereit zum Betrieb.
pub struct Hw {
    /// Port für den Treiber `cerebro-epd`.
    pub port: EpdPort<'static>,
    /// I²C-Bus mit dem SHTC3.
    pub i2c: I2cDriver<'static>,
}

/// Panel-Pins GPIO6 (Versorgung), 8 (BUSY), 9 (RST), 10 (D/C), 11 (CS), 12 (SCLK), 13 (SDI).
pub type EpdPins = (
    Gpio6<'static>,
    Gpio8<'static>,
    Gpio9<'static>,
    Gpio10<'static>,
    Gpio11<'static>,
    Gpio12<'static>,
    Gpio13<'static>,
);

/// Richtet SPI und Steuerleitungen des Panels ein. Prüft zuerst die Pinbelegung gegen `board.rs`.
/// Die Versorgung ist danach aus (HIGH), die Steuerleitungen LOW.
pub fn open_port(spi2: SPI2<'static>, epd: EpdPins) -> Result<EpdPort<'static>, EspError> {
    let (g6, g8, g9, g10, g11, g12, g13) = epd;
    for (name, actual, expected) in [
        ("EPD Versorgung", g6.pin(), board::EPD_POWER),
        ("EPD BUSY", g8.pin(), board::EPD_BUSY),
        ("EPD RST", g9.pin(), board::EPD_RST),
        ("EPD D/C", g10.pin(), board::EPD_DC),
        ("EPD CS", g11.pin(), board::EPD_CS),
        ("EPD SCLK", g12.pin(), board::EPD_SCLK),
        ("EPD SDI", g13.pin(), board::EPD_SDI),
    ] {
        expect_pin(name, actual, expected)?;
    }
    // Versorgung zuerst aus (HIGH), bevor irgendetwas anderes passiert.
    let mut power = PinDriver::output(g6)?;
    power.set_high()?;
    let mut rst = PinDriver::output(g9)?;
    rst.set_low()?;
    let mut dc = PinDriver::output(g10)?;
    dc.set_low()?;
    let mut cs = PinDriver::output(g11)?;
    cs.set_low()?;
    // Pull-down: Bei stromlosem oder fehlendem Panel hinge BUSY sonst in der Luft.
    let busy = PinDriver::input(g8, Pull::Down)?;

    let bus = SpiDriver::new(
        spi2,
        g12,
        g13,
        None::<AnyIOPin>,
        &DriverConfig::new().dma(Dma::Auto(FRAME_BYTES)),
    )?;
    // Nur Schreiben: bis 20 MHz erlaubt. Lesen ginge beim SSD1680 höchstens mit 2,5 MHz.
    let spi = SpiDeviceDriver::new(
        bus,
        None::<AnyOutputPin>,
        &SpiConfig::new().baudrate(10.MHz().into()),
    )?;
    Ok(EpdPort {
        spi,
        cs,
        dc,
        rst,
        power,
        busy,
        start: Instant::now(),
    })
}

/// Richtet Panel (siehe [`open_port`]) und einen eigenen I²C-Bus ein; für die Messwerkzeuge.
pub fn open(
    spi2: SPI2<'static>,
    i2c0: I2C0<'static>,
    epd: EpdPins,
    i2c: (Gpio47<'static>, Gpio48<'static>, Gpio42<'static>),
) -> Result<Hw, EspError> {
    let port = open_port(spi2, epd)?;
    let i2c = crate::bus::open_driver(i2c0, i2c.0, i2c.1, i2c.2)?;
    Ok(Hw { port, i2c })
}
