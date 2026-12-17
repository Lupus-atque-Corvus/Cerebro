//! Display-Messreihe (Auftrag Display, Teil 1): Dauer von DRF bis BUSY HIGH
//! für Voll-Refresh mit vier Farben, Voll-Refresh Schwarz/Weiß und den
//! schnellen Modus. Nur mit dem Feature `display-messung`.
//!
//! Jede Messung startet auf Druck der BOOT-Taste. Zwischen zwei Refreshs
//! liegen mindestens 180 s, gemessen wird nur zwischen 15 und 35 °C (SHTC3).
//! Jede Messung steht als Zeile `MESSUNG ...` im Log.

use std::time::{Duration, Instant};

use cerebro_core::shtc3;
use cerebro_epd::{
    Color, Epd, Error, FRAME_BYTES, Mode, Partial, PartialData, Port, PtlwFormat, Window,
    fill_frame,
};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{AnyIOPin, Input, Output, Pin, PinDriver, Pull};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::spi::config::{Config as SpiConfig, DriverConfig};
use esp_idf_svc::hal::spi::{Dma, SpiDeviceDriver, SpiDriver};
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use esp_idf_svc::sys::EspError;
use log::{error, info, warn};

use crate::{board, expect_pin};

/// Mindestabstand zwischen zwei Messungen (Auftrag Display, Teil 1).
const MIN_GAP: Duration = Duration::from_secs(180);

/// Erlaubter Temperaturbereich in Hundertstel °C.
const TEMP_RANGE_CENTI: std::ops::RangeInclusive<i32> = 1500..=3500;

/// Hardware des Panels für den Treiber.
struct EpdPort<'d> {
    spi: SpiDeviceDriver<'d, SpiDriver<'d>>,
    dc: PinDriver<'d, Output>,
    rst: PinDriver<'d, Output>,
    power: PinDriver<'d, Output>,
    busy: PinDriver<'d, Input>,
    start: Instant,
}

impl Port for EpdPort<'_> {
    fn set_power(&mut self, on: bool) {
        // LOW = an. Pegel setzen kann nicht fehlschlagen, solange der Treiber lebt.
        let _ = if on {
            self.power.set_low()
        } else {
            self.power.set_high()
        };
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
        if let Err(err) = self.spi.write(&[cmd]) {
            error!("SPI-Fehler bei Befehl {cmd:#04x}: {err}");
        }
    }
    fn data(&mut self, data: &[u8]) {
        let _ = self.dc.set_high();
        if let Err(err) = self.spi.write(data) {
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

/// Testbilder der Messreihe.
#[derive(Clone, Copy)]
enum Image {
    /// Vier Streifen von je 50 Zeilen, um `rot` Streifen verschoben.
    Bands { rot: usize },
    /// Obere Hälfte schwarz, untere weiß, oder umgekehrt.
    Half { inverted: bool },
    /// Schachbrett mit 20 px Kantenlänge.
    Checker,
    /// Ganz weiß.
    White,
    /// Ganz schwarz.
    Black,
}

impl Image {
    fn name(self) -> &'static str {
        match self {
            Image::Bands { .. } => "farben",
            Image::Half { inverted: false } => "halb",
            Image::Half { inverted: true } => "halb-invers",
            Image::Checker => "schach",
            Image::White => "weiss",
            Image::Black => "schwarz",
        }
    }

    fn render(self) -> Vec<u8> {
        const BANDS: [Color; 4] = [Color::Black, Color::White, Color::Yellow, Color::Red];
        let mut buf = vec![0u8; FRAME_BYTES];
        fill_frame(&mut buf, |x, y| match self {
            Image::Bands { rot } => BANDS[(y / 50 + rot) % 4],
            Image::Half { inverted } => {
                if (y < 100) != inverted {
                    Color::Black
                } else {
                    Color::White
                }
            }
            Image::Checker => {
                if (x / 20 + y / 20) % 2 == 0 {
                    Color::Black
                } else {
                    Color::White
                }
            }
            Image::White => Color::White,
            Image::Black => Color::Black,
        });
        buf
    }
}

/// Eine Messung: Variante laut Auftrag, Lauf, Modus, Bild.
struct Step {
    variant: &'static str,
    run: usize,
    mode: Mode,
    image: Image,
}

impl Step {
    /// Bilddaten im Format, das der Modus verlangt.
    fn frame(&self) -> Vec<u8> {
        let mut buf = self.image.render();
        if let Mode::Partial(Partial {
            data: PartialData::WindowOnly,
            window: w,
            ..
        }) = self.mode
        {
            // shortcut: nur für ein schwarzes Bild richtig (alle Bytes 0x00), sonst müsste
            // das Fenster ausgeschnitten werden; erst bei Bedarf ausbauen.
            let bytes = usize::from(w.x1 - w.x0 + 1) / 4 * usize::from(w.y1 - w.y0 + 1);
            buf.truncate(bytes);
        }
        buf
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Full => "voll",
        Mode::Fast => "schnell",
        Mode::Partial(p) if p.enable => "teil",
        Mode::Partial(_) => "voll-ptlw",
    }
}

/// Variante 4 (Feature `display-messung-teilfenster`): Fenster 200 x 24 ab Zeile 88.
///
/// Vor jedem Teilversuch steht das Panel ganz weiß; nach jedem folgt ein
/// Voll-Refresh mit PTLW und PMODE=0 auf ganz weiß (Auftrag Display, Teil 1).
fn plan_partial() -> Vec<Step> {
    let window = Window {
        x0: 0,
        x1: 199,
        y0: 88,
        y1: 111,
    };
    let tests = [
        ("4a-neun-voll", PtlwFormat::Nine, PartialData::FullFrame),
        ("4b-neun-fenster", PtlwFormat::Nine, PartialData::WindowOnly),
        ("4c-fuenf-voll", PtlwFormat::Five, PartialData::FullFrame),
        (
            "4d-fuenf-fenster",
            PtlwFormat::Five,
            PartialData::WindowOnly,
        ),
    ];
    let mut steps = Vec::new();
    for (variant, format, data) in tests {
        let partial = |window, enable| {
            Mode::Partial(Partial {
                window,
                format,
                data: PartialData::FullFrame,
                enable,
            })
        };
        let teil = Mode::Partial(Partial {
            window,
            format,
            data,
            enable: true,
        });
        steps.push(Step {
            variant,
            run: 1,
            mode: teil,
            image: Image::Black,
        });
        steps.push(Step {
            variant: "4-zurueck",
            run: 1,
            mode: partial(Window::FULL, false),
            image: Image::White,
        });
    }
    steps
}

fn plan() -> Vec<Step> {
    let bw = [
        Image::Half { inverted: false },
        Image::Half { inverted: true },
        Image::Checker,
    ];
    let mut steps = Vec::new();
    for run in 0..3 {
        steps.push(Step {
            variant: "1",
            run: run + 1,
            mode: Mode::Full,
            image: Image::Bands { rot: run },
        });
    }
    for (run, image) in bw.into_iter().enumerate() {
        steps.push(Step {
            variant: "2",
            run: run + 1,
            mode: Mode::Full,
            image,
        });
    }
    for (run, image) in bw.into_iter().enumerate() {
        steps.push(Step {
            variant: "3",
            run: run + 1,
            mode: Mode::Fast,
            image,
        });
    }
    // Voll-Refresh nach dem schnellen Modus: zeigt, ob Geisterbilder bleiben.
    steps.push(Step {
        variant: "3-voll",
        run: 1,
        mode: Mode::Full,
        image: Image::White,
    });
    steps
}

/// Liest die Temperatur des SHTC3 in Hundertstel °C.
fn read_temperature(i2c: &mut I2cDriver<'_>) -> Option<i32> {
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

fn centi(value: i32) -> String {
    format!(
        "{}{}.{:02}",
        if value < 0 { "-" } else { "" },
        value.abs() / 100,
        value.abs() % 100
    )
}

/// Läuft die Messreihe ab und kehrt danach nie zurück.
pub fn run(p: Peripherals) -> Result<(), EspError> {
    let pins = p.pins;
    for (name, actual, expected) in [
        ("EPD Versorgung", pins.gpio6.pin(), board::EPD_POWER),
        ("EPD BUSY", pins.gpio8.pin(), board::EPD_BUSY),
        ("EPD RST", pins.gpio9.pin(), board::EPD_RST),
        ("EPD D/C", pins.gpio10.pin(), board::EPD_DC),
        ("EPD CS", pins.gpio11.pin(), board::EPD_CS),
        ("EPD SCLK", pins.gpio12.pin(), board::EPD_SCLK),
        ("EPD SDI", pins.gpio13.pin(), board::EPD_SDI),
        ("I2C SDA", pins.gpio47.pin(), board::I2C_SDA),
        ("I2C SCL", pins.gpio48.pin(), board::I2C_SCL),
    ] {
        expect_pin(name, actual, expected)?;
    }
    // Versorgung zuerst aus (HIGH), Reset HIGH, bevor irgendetwas anderes passiert.
    let mut power = PinDriver::output(pins.gpio6)?;
    power.set_high()?;
    let mut rst = PinDriver::output(pins.gpio9)?;
    rst.set_high()?;
    let dc = PinDriver::output(pins.gpio10)?;
    let busy = PinDriver::input(pins.gpio8, Pull::Floating)?;

    let bus = SpiDriver::new(
        p.spi2,
        pins.gpio12,
        pins.gpio13,
        None::<AnyIOPin>,
        &DriverConfig::new().dma(Dma::Auto(FRAME_BYTES)),
    )?;
    let spi = SpiDeviceDriver::new(
        bus,
        Some(pins.gpio11),
        &SpiConfig::new().baudrate(10.MHz().into()),
    )?;
    let mut i2c = I2cDriver::new(
        p.i2c0,
        pins.gpio47,
        pins.gpio48,
        &I2cConfig::new().baudrate(100.kHz().into()),
    )?;

    expect_pin("BOOT", pins.gpio0.pin(), board::BOOT)?;
    let boot = PinDriver::input(pins.gpio0, Pull::Up)?;

    let nvs = EspNvs::new(EspDefaultNvsPartition::take()?, "epd", true)?;
    let mut refreshes = nvs.get_u32("refreshes")?.unwrap_or(0);
    info!("Display-Messreihe: bisher {refreshes} Refreshs in NVS");

    let mut epd = Epd::new(EpdPort {
        spi,
        dc,
        rst,
        power,
        busy,
        start: Instant::now(),
    });
    info!(
        "Pegel vor dem Einschalten: BUSY GPIO{} = {}, Versorgung GPIO{} HIGH (aus)",
        board::EPD_BUSY,
        if epd.port().busy_high() {
            "HIGH"
        } else {
            "LOW"
        },
        board::EPD_POWER
    );

    let steps = if cfg!(feature = "display-messung-teilfenster") {
        plan_partial()
    } else {
        plan()
    };
    let total = steps.len();
    for (index, step) in steps.iter().enumerate() {
        if index > 0 {
            info!("Pause {} s bis zur nächsten Messung", MIN_GAP.as_secs());
            FreeRtos::delay_ms(u32::try_from(MIN_GAP.as_millis()).unwrap_or(u32::MAX));
        }
        // Jede Messung startet erst auf Tastendruck, damit Traum das Bild
        // zwischen zwei Refreshs ansehen und beschreiben kann.
        info!(
            "Bereit für Messung {}/{}: BOOT drücken zum Starten",
            index + 1,
            total
        );
        while boot.is_high() {
            FreeRtos::delay_ms(20);
        }
        while boot.is_low() {
            FreeRtos::delay_ms(20);
        }
        let Some(temp) = read_temperature(&mut i2c) else {
            error!("ABBRUCH: SHTC3 nicht lesbar, ohne Temperatur wird nicht gemessen");
            break;
        };
        if !TEMP_RANGE_CENTI.contains(&temp) {
            error!(
                "ABBRUCH: {} °C liegt außerhalb von 15 bis 35 °C",
                centi(temp)
            );
            break;
        }
        let mode = mode_name(step.mode);
        info!(
            "Messung {}/{}: Variante {} Lauf {} Modus {mode} Bild {} bei {} °C",
            index + 1,
            total,
            step.variant,
            step.run,
            step.image.name(),
            centi(temp)
        );
        if let Image::Bands { rot } = step.image {
            let codes = ["00", "01", "10", "11"];
            let order: Vec<_> = (0..4).map(|band| codes[(band + rot) % 4]).collect();
            info!(
                "Farbcodes der Streifen von oben nach unten: {}",
                order.join(" ")
            );
        }

        refreshes += 1;
        // Vor dem Refresh zählen: Auch ein abgebrochener Versuch belastet das Panel.
        nvs.set_u32("refreshes", refreshes)?;
        match epd.refresh(step.mode, &step.frame()) {
            Ok(report) => info!(
                "MESSUNG variante={} lauf={} modus={mode} bild={} temp_c={} drf_ms={} busy_fiel={} \
                 busy_ohne_strom={} busy_nach_reset={} reset_bis_busy_ms={} refreshs_nvs={refreshes}",
                step.variant,
                step.run,
                step.image.name(),
                centi(temp),
                report.drf_ms,
                report.busy_fell,
                report.busy_unpowered,
                report.busy_after_reset,
                report.reset_busy_ms,
            ),
            Err(Error::BusyTimeout) => {
                error!("ABBRUCH: BUSY blieb 60 s LOW, Panel ist stromlos");
                break;
            }
            Err(err) => {
                error!("ABBRUCH: {err:?}, Panel ist stromlos");
                break;
            }
        }
    }
    warn!("Display-Messreihe beendet, Firmware ruht");
    loop {
        FreeRtos::delay_ms(1000);
    }
}
