//! Lesewerkzeug für das Panel (Auftrag Display, Teil 1 und Teil 3 Schritt 1):
//! prüft, ob GPIO13 lesbar ist (Befehl 0x70 REV), probiert die Reset-Pulsbreiten
//! 50, 20 und 2 ms und sichert das MTP rein lesend (0x92 RMTP, 0xA3, 0xA4).
//! Nur mit dem Feature `display-ident`.
//!
//! **Fällt mit Rev K weg, sobald das neue Panel am Board läuft.** Nur für das alte
//! Farbpanel (SSD2681): `main.rs` startet es nur, wenn dieses in den Einstellungen gewählt ist.
//!
//! Gesendet werden ausschließlich die Lesebefehle aus [`READ_ONLY`]; es gibt
//! keinen Weg, einen anderen Befehl zu senden. Es wird kein Bild gezeichnet.
//! Die Leitungen werden von Hand bewegt (Bit-Banging, rund 100 kHz), weil
//! GPIO13 zwischen Senden und Lesen umschalten muss (Halbduplex).

use std::time::{Duration, Instant};

use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{Output, Pin, PinDriver, Pull};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::sys::{self, EspError};
use log::{error, info, warn};

use crate::{board, expect_pin};

/// Die einzigen Befehle dieses Werkzeugs: REV, RMTP, PGM_STAT, MTP_STAT.
const READ_ONLY: [u8; 4] = [0x70, 0x92, 0xA3, 0xA4];

/// Größe des MTP laut Datenblatt (4 KB).
const MTP_BYTES: usize = 4096;

/// Längste Wartezeit auf BUSY HIGH.
const BUSY_TIMEOUT: Duration = Duration::from_secs(60);

/// Halbe Taktperiode in µs.
const HALF_US: u32 = 5;

/// Wie gelesen wird: Takt, auf dem abgetastet wird, und Zahl der Leerbits.
#[derive(Clone, Copy, Debug)]
struct ReadMode {
    sample_on_low: bool,
    dummy_bits: u8,
}

struct Bus<'d> {
    power: PinDriver<'d, Output>,
    rst: PinDriver<'d, Output>,
    dc: PinDriver<'d, Output>,
    cs: PinDriver<'d, Output>,
    sclk: PinDriver<'d, Output>,
    busy: PinDriver<'d, esp_idf_svc::hal::gpio::Input>,
}

const SDA: i32 = board::EPD_SDI;

fn sda_out(level: bool) {
    // SAFETY: GPIO13 gehört in diesem Modus niemand sonst.
    unsafe {
        sys::gpio_set_direction(SDA, sys::gpio_mode_t_GPIO_MODE_OUTPUT);
        sys::gpio_set_level(SDA, u32::from(level));
    }
}

fn sda_in() -> bool {
    // SAFETY: wie oben.
    unsafe {
        sys::gpio_set_direction(SDA, sys::gpio_mode_t_GPIO_MODE_INPUT);
        sys::gpio_get_level(SDA) != 0
    }
}

fn delay() {
    // SAFETY: Reine Warteschleife der ROM.
    unsafe { sys::esp_rom_delay_us(HALF_US) };
}

impl Bus<'_> {
    fn write_byte(&mut self, byte: u8) {
        for bit in (0..8).rev() {
            let _ = self.sclk.set_low();
            sda_out(byte >> bit & 1 == 1);
            delay();
            let _ = self.sclk.set_high();
            delay();
        }
        let _ = self.sclk.set_low();
    }

    fn read_bits(&mut self, count: usize, mode: ReadMode) -> Vec<bool> {
        let mut bits = Vec::with_capacity(count);
        let _ = sda_in();
        for _ in 0..count {
            let _ = self.sclk.set_low();
            delay();
            let low_sample = sda_in();
            let _ = self.sclk.set_high();
            delay();
            let high_sample = sda_in();
            bits.push(if mode.sample_on_low {
                low_sample
            } else {
                high_sample
            });
        }
        let _ = self.sclk.set_low();
        bits
    }

    /// Sendet einen Lesebefehl und liest `len` Byte (CS bleibt dabei LOW).
    fn read_command(&mut self, cmd: u8, len: usize, mode: ReadMode) -> Vec<u8> {
        assert!(
            READ_ONLY.contains(&cmd),
            "Befehl {cmd:#04x} ist nicht erlaubt"
        );
        let _ = self.cs.set_low();
        let _ = self.dc.set_low();
        self.write_byte(cmd);
        let _ = self.dc.set_high();
        let bits = self.read_bits(usize::from(mode.dummy_bits) + len * 8, mode);
        let _ = self.cs.set_high();
        sda_out(false);
        bits[usize::from(mode.dummy_bits)..]
            .chunks(8)
            .map(|byte| byte.iter().fold(0u8, |acc, &b| (acc << 1) | u8::from(b)))
            .collect()
    }

    fn wait_busy_high(&mut self) -> Result<(), ()> {
        let start = Instant::now();
        while self.busy.is_low() {
            if start.elapsed() > BUSY_TIMEOUT {
                return Err(());
            }
            FreeRtos::delay_ms(1);
        }
        Ok(())
    }

    fn reset(&mut self, low_ms: u32) -> Result<(), ()> {
        let _ = self.power.set_low(); // LOW = Panel an
        FreeRtos::delay_ms(25);
        let _ = self.rst.set_low();
        FreeRtos::delay_ms(low_ms);
        let _ = self.rst.set_high();
        FreeRtos::delay_ms(50);
        self.wait_busy_high()
    }

    fn power_off(&mut self) {
        let _ = self.power.set_high();
        // Kein Pegel am stromlosen Panel (SCLK und SDI liegen schon LOW).
        let _ = self.rst.set_low();
        let _ = self.dc.set_low();
        let _ = self.cs.set_low();
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Bei jedem Ausgang das Panel stromlos schalten.
pub fn run(p: Peripherals) -> Result<(), EspError> {
    let pins = p.pins;
    expect_pin("EPD Versorgung", pins.gpio6.pin(), board::EPD_POWER)?;
    expect_pin("EPD RST", pins.gpio9.pin(), board::EPD_RST)?;
    expect_pin("EPD D/C", pins.gpio10.pin(), board::EPD_DC)?;
    expect_pin("EPD CS", pins.gpio11.pin(), board::EPD_CS)?;
    expect_pin("EPD SCLK", pins.gpio12.pin(), board::EPD_SCLK)?;
    expect_pin("EPD BUSY", pins.gpio8.pin(), board::EPD_BUSY)?;
    let mut power = PinDriver::output(pins.gpio6)?;
    power.set_high()?;
    let mut rst = PinDriver::output(pins.gpio9)?;
    rst.set_high()?;
    let dc = PinDriver::output(pins.gpio10)?;
    let mut cs = PinDriver::output(pins.gpio11)?;
    cs.set_high()?;
    let mut sclk = PinDriver::output(pins.gpio12)?;
    sclk.set_low()?;
    let busy = PinDriver::input(pins.gpio8, Pull::Floating)?;
    sda_out(false);
    let mut bus = Bus {
        power,
        rst,
        dc,
        cs,
        sclk,
        busy,
    };

    // 1. Reset mit 50 ms (Hersteller), REV in allen vier Lesearten probieren.
    if bus.reset(50).is_err() {
        error!("ABBRUCH: BUSY blieb nach dem Reset 60 s LOW");
        bus.power_off();
        idle();
    }
    let mut chosen = None;
    for (sample_on_low, dummy_bits) in [(false, 0), (true, 0), (false, 1), (true, 1)] {
        let mode = ReadMode {
            sample_on_low,
            dummy_bits,
        };
        let rev = bus.read_command(0x70, 3, mode);
        info!("REV (0x70) mit {mode:?}: {}", hex(&rev));
        if rev == [0x48, 0x01, 0x01] && chosen.is_none() {
            chosen = Some(mode);
        }
    }
    let Some(mode) = chosen else {
        warn!(
            "GPIO13 liefert keine gültige REV (erwartet 48 01 01): nicht lesbar, keine MTP-Sicherung"
        );
        bus.power_off();
        idle()
    };
    info!("GPIO13 ist lesbar, Leseart {mode:?}");

    // 2. Reset-Pulsbreiten: Der Chip muss danach antworten (BUSY HIGH, REV 48 01 01).
    for low_ms in [50, 20, 2] {
        let reset = bus.reset(low_ms);
        let rev = bus.read_command(0x70, 3, mode);
        info!(
            "RESET_PULS ms={low_ms} busy_high={} rev={} ok={}",
            reset.is_ok(),
            hex(&rev),
            reset.is_ok() && rev == [0x48, 0x01, 0x01]
        );
    }

    // 3. Status und MTP, rein lesend.
    bus.reset(50).ok();
    let pgm = bus.read_command(0xA3, 1, mode);
    let mtp_stat = bus.read_command(0xA4, 3, mode);
    info!(
        "PGM_STAT (0xA3) {} | MTP_STAT (0xA4) {}",
        hex(&pgm),
        hex(&mtp_stat)
    );

    let first = bus.read_command(0x92, 1 + MTP_BYTES, mode);
    bus.reset(50).ok();
    let second = bus.read_command(0x92, 1 + MTP_BYTES, mode);
    bus.power_off();
    let (first, second) = (&first[1..], &second[1..]); // erstes Byte ist Dummy
    info!(
        "MTP gelesen: {} Byte, beide Lesungen gleich: {}",
        first.len(),
        first == second
    );
    let nonzero = first.iter().filter(|&&b| b != 0).count();
    info!(
        "MTP: {nonzero} Byte ungleich 0x00, {} Byte ungleich 0xFF",
        first.iter().filter(|&&b| b != 0xFF).count()
    );
    for (i, line) in first.chunks(32).enumerate() {
        info!("MTP {:04x}: {}", i * 32, hex(line));
    }
    info!("MTP_ENDE");
    idle()
}

fn idle() -> ! {
    warn!("Lesewerkzeug beendet, Panel stromlos");
    loop {
        FreeRtos::delay_ms(1000);
    }
}
