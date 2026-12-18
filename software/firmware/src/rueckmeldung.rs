//! Rückmeldung (F2): Status-LED auf GPIO43 (aktiv LOW) und Vibrationsmotor auf
//! GPIO44 (LEDC-PWM über den MOSFET). Die Muster liefert `cerebro_core::feedback`.
//!
//! Hartes Verbot hier, unabhängig von den Mustern: Der Motor läuft nie, solange
//! eine Aufnahme läuft, und die LED leuchtet während jeder Aufnahme (Grundzustand
//! an); nur Muster der Spezifikation 3.3 dürfen sie kurz unterbrechen.

use cerebro_core::feedback::{Cue, LedBase, Player};
use esp_idf_svc::hal::gpio::{Output, PinDriver};
use esp_idf_svc::hal::ledc::LedcDriver;
use esp_idf_svc::sys::EspError;
use log::{info, warn};

/// Motorstärke in Prozent der PWM (Spezifikation 3.3 lässt sie offen).
const MOTOR_DUTY_PERCENT: u32 = 100;

/// LED, Motor und Mustersteuerung.
pub struct Rueckmeldung {
    led: PinDriver<'static, Output>,
    motor: LedcDriver<'static>,
    player: Player,
    base: LedBase,
    recording: bool,
    last: (bool, bool),
    audio: Option<crate::audio::Audio>,
}

impl Rueckmeldung {
    /// Setzt LED aus und Motor aus.
    pub fn new(
        mut led: PinDriver<'static, Output>,
        mut motor: LedcDriver<'static>,
        audio: Option<crate::audio::Audio>,
    ) -> Result<Self, EspError> {
        led.set_high()?;
        motor.set_duty(0)?;
        Ok(Self {
            led,
            motor,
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

    /// Meldet Beginn und Ende der Aufnahme: bestimmt den Grundzustand der LED.
    pub fn set_recording(&mut self, recording: bool) {
        self.recording = recording;
        self.base = if recording { LedBase::On } else { LedBase::Off };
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
        // Sicherung zusätzlich zum `quiet`-Flag des Spielers.
        let motor_on = out.motor && !self.recording;
        let duty = if motor_on {
            self.motor.get_max_duty() * MOTOR_DUTY_PERCENT / 100
        } else {
            0
        };
        if (motor_on, out.led) != self.last {
            self.last = (motor_on, out.led);
            info!(
                "Rückmeldung bei {now_ms} ms: Motor {}, LED {}",
                on_off(motor_on),
                on_off(out.led)
            );
        }
        if let Err(err) = self.motor.set_duty(duty) {
            warn!("Motor: PWM nicht gesetzt: {err}");
        }
        let result = if out.led {
            self.led.set_low()
        } else {
            self.led.set_high()
        };
        if let Err(err) = result {
            warn!("LED nicht gesetzt: {err}");
        }
        if let Some(tone) = out.tone {
            match &self.audio {
                Some(audio) => audio.tone(tone),
                None => info!("Ton {tone:?} (kein Codec)"),
            }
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
