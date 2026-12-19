//! Audio über den ES8311 (F2 Töne, F3 Mikrofon, F6 Wiedergabe).
//!
//! Registerfolge nach dem Espressif-Treiber `es8311.c` aus dem Waveshare-Beispiel
//! `ESP32-S3-ePaper-1.54G/Example/Arduino_3.2.0/examples/07_Audio_out` (Stand
//! a92097f, SPDX: Apache-2.0, Copyright 2015-2022 Espressif Systems), dort für dieses
//! Board verwendet. Übernommen sind nur die Werte für 16 kHz, 16 Bit, MCLK = 256 × fs
//! vom MCLK-Pin, Codec als I²S-Slave (Entscheidung Traum 18.12.2026, `NOTICE.md`).
//!
//! I²S: MCLK GPIO14, BCLK GPIO15, LRCK GPIO38, Daten vom Codec GPIO16, zum Codec
//! GPIO45. GPIO42 versorgt den Audioteil (LOW = an, `Audio_PWR_PIN` im ESP-IDF-Beispiel
//! 07_Audio_Test), GPIO46 schaltet den Verstärker (HIGH = an, dort `pa: 46`). Der
//! Verstärker ist nur während der Wiedergabe an (Strom, Rauschen).

use std::f32::consts::PI;
use std::io;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};

use cerebro_core::feedback::Tone;
use cerebro_core::recording::SAMPLE_RATE;
use esp_idf_svc::hal::delay::{BLOCK, FreeRtos};
use esp_idf_svc::hal::gpio::{
    Gpio14, Gpio15, Gpio16, Gpio38, Gpio42, Gpio45, Gpio46, Output, PinDriver,
};
use esp_idf_svc::hal::i2s::config::{
    Config, DataBitWidth, MclkMultiple, SlotMode, StdClkConfig, StdConfig, StdGpioConfig,
    StdSlotConfig, StdSlotMask,
};
use esp_idf_svc::hal::i2s::{I2S0, I2sBiDir, I2sDriver};
use esp_idf_svc::sys::EspError;
use log::{info, warn};

use crate::aufnahme::AudioSource;
use crate::bus::{self, Bus};

/// I²C-Adresse des ES8311 (CE an GND).
const ADDR: u8 = 0x18;
/// Zeitlimit je I²C-Zugriff in Ticks.
const I2C_TIMEOUT: u32 = 100;
/// Lautstärke 0 bis 100 (wie im Beispiel 70).
const VOLUME: u32 = 70;
/// Mikrofonverstärkung in 6-dB-Schritten (Register 0x16; 4 = 24 dB).
// shortcut: fester Wert, am Board mit Sprache einstellen
const MIC_GAIN: u8 = 4;
/// DMA-Puffer: 16 × 512 Frames ≈ 0,5 s. Die Puffergröße (Frames × 2 Byte) muss ein
/// Vielfaches von 4 sein: ESP-IDF rundet auf dem S3 nicht auf, und 511 Frames (1022 Byte)
/// standen im Verdacht, den Heap hinter dem Puffer zu beschädigen.
const DMA_BUFFERS: u32 = 16;
const DMA_FRAMES: u32 = 512;

/// Schreibt die Init-Folge in den Codec (Quelle siehe Modulkopf).
fn init_codec(bus: &Bus) -> Result<(), EspError> {
    bus::with(bus, |i2c| {
        let mut w = |reg: u8, val: u8| i2c.write(ADDR, &[reg, val], I2C_TIMEOUT);
        // Zurücksetzen, dann einschalten
        w(0x00, 0x1F)?;
        FreeRtos::delay_ms(20);
        w(0x00, 0x00)?;
        w(0x00, 0x80)?;
        // Takt: MCLK vom Pin, alle Takte an
        w(0x01, 0x3F)?;
        // Teiler für MCLK 4,096 MHz, 16 kHz: pre_div 1, mult 1×, adc/dac_div 1,
        // single speed, OSR 0x10, LRCK 0x00FF, BCLK-Teiler 4
        w(0x02, 0x00)?;
        w(0x03, 0x10)?;
        w(0x04, 0x10)?;
        w(0x05, 0x00)?;
        w(0x06, 0x03)?;
        w(0x07, 0x00)?;
        w(0x08, 0xFF)?;
        // Serielle Schnittstelle: Slave (Reg 0x00 Bit 6 = 0, steht schon), I²S, 16 Bit ein und aus
        w(0x09, 0x0C)?;
        w(0x0A, 0x0C)?;
        // Analogteil, PGA und ADC-Modulator, DAC, Ausgang
        w(0x0D, 0x01)?;
        w(0x0E, 0x02)?;
        w(0x12, 0x00)?;
        w(0x13, 0x10)?;
        // ADC: Equalizer aus, Gleichanteil weg; DAC-Equalizer aus
        w(0x1C, 0x6A)?;
        w(0x37, 0x08)?;
        // Lautstärke, Mikrofon analog mit PGA, ADC-Lautstärke, Mikrofonverstärkung
        w(0x32, u8::try_from(VOLUME * 256 / 100 - 1).unwrap_or(0xB2))?;
        w(0x17, 0xC8)?;
        w(0x14, 0x1A)?;
        w(0x16, MIC_GAIN)?;
        Ok(())
    })
}

/// Liest die Chip-Kennung (Register 0xFD, 0xFE; ES8311: 0x83, 0x11).
fn chip_id(bus: &Bus) -> Option<[u8; 2]> {
    bus::with(bus, |i2c| {
        let mut id = [0u8; 2];
        i2c.write_read(ADDR, &[0xFD], &mut id[..1], I2C_TIMEOUT)
            .ok()?;
        i2c.write_read(ADDR, &[0xFE], &mut id[1..], I2C_TIMEOUT)
            .ok()?;
        Some(id)
    })
}

struct Inner {
    i2s: I2sDriver<'static, I2sBiDir>,
    _power: PinDriver<'static, Output>,
    amp: PinDriver<'static, Output>,
}

enum Cmd {
    Tone(Tone),
    Wav(String),
}

/// Zugriff auf Codec und I²S; klonbar.
#[derive(Clone)]
pub struct Audio {
    inner: Arc<Mutex<Inner>>,
    tx: Sender<Cmd>,
}

/// Pins des Audioteils.
pub type AudioPins = (
    Gpio14<'static>,
    Gpio15<'static>,
    Gpio38<'static>,
    Gpio16<'static>,
    Gpio45<'static>,
    Gpio42<'static>,
    Gpio46<'static>,
);

impl Audio {
    /// Richtet Codec, I²S und Verstärker ein und startet den Wiedergabe-Thread.
    ///
    /// # Errors
    ///
    /// Wenn der Codec nicht antwortet oder I²S nicht startet.
    pub fn open(i2s0: I2S0<'static>, pins: AudioPins, bus: &Bus) -> Result<Self, EspError> {
        let (mclk, bclk, ws, din, dout, power, amp) = pins;
        // Verstärker aus, damit beim Einrichten nichts knackt; Audioteil an.
        let mut amp = PinDriver::output(amp)?;
        amp.set_low()?;
        let mut power = PinDriver::output(power)?;
        power.set_low()?;
        FreeRtos::delay_ms(10);
        match chip_id(bus) {
            Some(id) => info!("ES8311: Kennung {:02X} {:02X}", id[0], id[1]),
            None => warn!("ES8311: antwortet nicht auf 0x18"),
        }
        let config = StdConfig::new(
            Config::default()
                .dma_buffer_count(DMA_BUFFERS)
                .frames_per_buffer(DMA_FRAMES)
                .auto_clear(true),
            StdClkConfig::from_sample_rate_hz(SAMPLE_RATE).mclk_multiple(MclkMultiple::M256),
            StdSlotConfig::philips_slot_default(DataBitWidth::Bits16, SlotMode::Mono)
                .slot_mode_mask(SlotMode::Mono, StdSlotMask::Left),
            StdGpioConfig::default(),
        );
        let mut i2s = I2sDriver::new_std_bidir(i2s0, &config, bclk, din, dout, Some(mclk), ws)?;
        // Im Vollduplex erzeugt der Sendekanal MCLK, BCLK und LRCK; ohne ihn liefert der
        // Empfang nichts. Beide laufen dauerhaft, gesendet wird sonst Stille (auto_clear).
        // shortcut: I²S und Codec bleiben an (einige mA), abschalten mit F8-Ruhezustand
        i2s.tx_enable()?;
        i2s.rx_enable()?;
        init_codec(bus)?;
        info!("ES8311: eingerichtet (16 kHz, 16 Bit, MCLK 4,096 MHz)");
        let inner = Arc::new(Mutex::new(Inner {
            i2s,
            _power: power,
            amp,
        }));
        let (tx, rx) = channel::<Cmd>();
        let worker = Arc::clone(&inner);
        std::thread::Builder::new()
            .name("audio".into())
            .stack_size(8 * 1024)
            .spawn(move || {
                while let Ok(cmd) = rx.recv() {
                    let samples = match cmd {
                        Cmd::Tone(tone) => tone_samples(tone),
                        Cmd::Wav(path) => match read_wav(&path) {
                            Ok(s) => s,
                            Err(err) => {
                                warn!("Wiedergabe {path}: {err}");
                                continue;
                            }
                        },
                    };
                    let mut guard = worker.lock().unwrap_or_else(PoisonError::into_inner);
                    if let Err(err) = play(&mut guard, &samples) {
                        warn!("Wiedergabe gescheitert: {err}");
                    }
                }
            })
            .map_err(|_| EspError::from_infallible::<{ esp_idf_svc::sys::ESP_FAIL }>())?;
        Ok(Self { inner, tx })
    }

    /// Spielt einen Ton, ohne zu warten.
    pub fn tone(&self, tone: Tone) {
        let _ = self.tx.send(Cmd::Tone(tone));
    }

    /// Spielt eine WAV-Datei (16 kHz, 16 Bit, mono), ohne zu warten.
    pub fn play_wav(&self, path: &str) {
        let _ = self.tx.send(Cmd::Wav(path.to_owned()));
    }

    /// Tonquelle für die Aufnahme (Mikrofon über den ES8311-ADC).
    #[must_use]
    pub fn source(&self) -> MicSource {
        MicSource {
            inner: Arc::clone(&self.inner),
            drained: false,
            buf: Vec::new(),
        }
    }
}

/// Töne nach Spezifikation 3.3: Start kurz und hoch (passt in die 80 ms des
/// Startpulses), Fehler lang und tief.
fn tone_samples(tone: Tone) -> Vec<i16> {
    let (freq, ms) = match tone {
        Tone::Start => (1500.0_f32, 70_u32),
        Tone::Error => (400.0, 400),
    };
    let n = SAMPLE_RATE * ms / 1000;
    (0..n)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            // 5 ms Ein- und Ausblenden gegen Knacken
            let edge = (i.min(n - i) as f32 / (SAMPLE_RATE as f32 * 0.005)).min(1.0);
            (f32::sin(2.0 * PI * freq * t) * edge * 12_000.0) as i16
        })
        .collect()
}

/// Liest eine WAV-Datei im Gerätformat; andere Formate werden abgelehnt.
fn read_wav(path: &str) -> io::Result<Vec<i16>> {
    let data = std::fs::read(path)?;
    let ok = data.len() >= 44
        && &data[..4] == b"RIFF"
        && &data[8..12] == b"WAVE"
        && u16::from_le_bytes([data[22], data[23]]) == 1
        && u32::from_le_bytes([data[24], data[25], data[26], data[27]]) == SAMPLE_RATE
        && u16::from_le_bytes([data[34], data[35]]) == 16;
    if !ok {
        return Err(io::Error::other("kein WAV mit 16 kHz, 16 Bit, mono"));
    }
    Ok(data[44..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes(*b))
        .collect())
}

fn play(inner: &mut Inner, samples: &[i16]) -> Result<(), EspError> {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    inner.amp.set_high()?;
    let result = inner.i2s.write_all(&bytes, BLOCK);
    // Warten, bis die DMA-Puffer ausgespielt sind (höchstens deren Länge), dann Verstärker aus.
    let queued = u32::try_from(samples.len())
        .unwrap_or(u32::MAX)
        .min(DMA_BUFFERS * DMA_FRAMES);
    FreeRtos::delay_ms(queued * 1000 / SAMPLE_RATE + 20);
    inner.amp.set_low()?;
    result
}

/// Mikrofon als [`AudioSource`]. Hält den I²S-Zugriff nur je Lesevorgang.
pub struct MicSource {
    inner: Arc<Mutex<Inner>>,
    /// Alte Daten aus dem DMA-Puffer schon verworfen.
    drained: bool,
    buf: Vec<u8>,
}

impl AudioSource for MicSource {
    fn read(&mut self, out: &mut [i16]) -> io::Result<usize> {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        self.buf.resize(out.len() * 2, 0);
        if !self.drained {
            // Bis zu 0,5 s von vor dem Start liegen im Puffer; die gehören nicht zur Aufnahme.
            while matches!(guard.i2s.read(&mut self.buf, 0), Ok(n) if n > 0) {}
            self.drained = true;
        }
        let n = guard
            .i2s
            .read(&mut self.buf, 1000)
            .map_err(io::Error::other)?;
        for (sample, b) in out.iter_mut().zip(self.buf[..n].as_chunks::<2>().0) {
            *sample = i16::from_le_bytes(*b);
        }
        Ok(n / 2)
    }
}
