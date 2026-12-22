//! Rückmeldung (F2): Status-LED auf GPIO44 (aktiv LOW) und Vibration über die
//! Zusatzplatine. Die Muster liefert `cerebro_core::feedback`.
//!
//! Hartes Verbot, unabhängig von den Mustern: Der Motor läuft nie, solange eine
//! Aufnahme läuft (gesperrt in `cerebro_core::haptics`), und die LED leuchtet während
//! jeder Aufnahme (Grundzustand an); nur Muster der Spezifikation 3.3 dürfen sie kurz
//! unterbrechen.

use cerebro_core::feedback::{Cue, LedBase, Player};
use esp_idf_svc::hal::gpio::{Output, PinDriver};
use esp_idf_svc::sys::EspError;
use log::{info, warn};

use crate::zusatzplatine::Vibration;

/// LED, Motor und Mustersteuerung.
pub struct Rueckmeldung {
    led: PinDriver<'static, Output>,
    /// Öffentlich für die Kalibrierung über die Konsole; `None` ohne Zusatzplatine.
    pub vibration: Option<Vibration>,
    player: Player,
    base: LedBase,
    recording: bool,
    last: (bool, bool),
    audio: Option<crate::audio::Audio>,
}

impl Rueckmeldung {
    /// Setzt die LED aus; der Motor steht schon seit [`Vibration::open`].
    pub fn new(
        mut led: PinDriver<'static, Output>,
        vibration: Option<Vibration>,
        audio: Option<crate::audio::Audio>,
    ) -> Result<Self, EspError> {
        led.set_high()?;
        Ok(Self {
            led,
            vibration,
            player: Player::new(),
            base: LedBase::Off,
            recording: false,
            last: (false, false),
            audio,
        })
    }

    /// Startet ein Muster; während einer Aufnahme ohne Motor und Ton.
    pub fn cue(&mut self, cue: Cue, now_ms: u64) {
        self.player.start(cue, wrap(now_ms), self.recording);
    }

    /// Meldet Beginn und Ende der Aufnahme: Die LED schaltet sofort und der Motor ist
    /// währenddessen gesperrt. Den Beginn vor der ersten Probe melden, das Ende nach der letzten.
    pub fn set_recording(&mut self, recording: bool) {
        self.recording = recording;
        self.base = if recording { LedBase::On } else { LedBase::Off };
        self.set_led(recording);
        if let Some(vibration) = &mut self.vibration {
            vibration.set_recording(recording);
        }
    }

    /// Hält den Motor vor dem Herunterfahren an; danach läuft kein `poll` mehr.
    pub fn stop_motor(&mut self) {
        if let Some(vibration) = &mut self.vibration {
            vibration.stop();
        }
    }

    /// Wartet auf eine Antwort: LED blinkt.
    pub fn set_waiting_for_answer(&mut self, waiting: bool) {
        if !self.recording {
            self.base = if waiting {
                LedBase::Blink
            } else {
                LedBase::Off
            };
        }
    }

    /// Setzt den Zustand auf die Pins um; alle paar Millisekunden aufrufen.
    pub fn poll(&mut self, now_ms: u64) {
        let out = self.player.poll(wrap(now_ms), self.base);
        let motor_on = out.motor && !self.recording;
        if (motor_on, out.led) != self.last {
            self.last = (motor_on, out.led);
            info!(
                "Rückmeldung bei {now_ms} ms: Motor {}, LED {}",
                on_off(motor_on),
                on_off(out.led)
            );
        }
        if let Some(vibration) = &mut self.vibration {
            vibration.poll(motor_on, wrap(now_ms));
        }
        self.set_led(out.led);
        if let Some(tone) = out.tone {
            match &self.audio {
                Some(audio) => audio.tone(tone),
                None => info!("Ton {tone:?} (kein Codec)"),
            }
        }
    }

    fn set_led(&mut self, on: bool) {
        let result = if on {
            self.led.set_low()
        } else {
            self.led.set_high()
        };
        if let Err(err) = result {
            warn!("LED nicht gesetzt: {err}");
        }
    }
}

/// Zeit in 32 Bit; der Spieler rechnet mit Überlauf.
const fn wrap(now_ms: u64) -> u32 {
    (now_ms & 0xFFFF_FFFF) as u32
}

const fn on_off(on: bool) -> &'static str {
    if on { "an" } else { "aus" }
}
