//! Vibration über den DRV2605L (I²C 0x5A) mit dem LRA Vybronics VLV041235L
//! (Hardware Rev K). Die Muster kommen aus [`crate::feedback`]; hier steht, welche
//! Register dafür geschrieben werden.
//!
//! Regeln, die hier unten erzwungen werden:
//! - Während einer Aufnahme steht der Treiber im Standby, egal was der Aufrufer will.
//! - Register 0x1E (Control4) gibt es in [`Reg`] nicht: Sein Bit 0 brennt die
//!   Einstellungen einmalig und unumkehrbar in den Chip (OTP).
//!
//! Quellen: TI SLOS854D (DRV2605L, März 2018), Vybronics VLV041235L vom 18.10.2023.

/// I²C-Adresse des DRV2605L (fest, TI 8.5.3.1).
pub const ADDRESS: u8 = 0x5A;
/// Geräte-ID des DRV2605L in den Bits 7 bis 5 von [`Reg::Status`] (TI Tabelle 4).
pub const DEVICE_ID: u8 = 7;

/// Register, die dieser Treiber benutzt (TI Tabelle 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reg {
    /// Geräte-ID und Fehlerbits.
    Status = 0x00,
    /// Betriebsart und Standby.
    Mode = 0x01,
    /// Stärke in der Betriebsart RTP (Real-Time Playback), mit Vorzeichen.
    RtpInput = 0x02,
    /// Startet die Auto-Kalibrierung, fällt am Ende von selbst auf 0.
    Go = 0x0C,
    /// Nennspannung.
    RatedVoltage = 0x16,
    /// Obergrenze der Spitzenspannung.
    OdClamp = 0x17,
    /// Ergebnis der Kalibrierung: Ausgleich der Verluste.
    CalComp = 0x18,
    /// Ergebnis der Kalibrierung: Gegenspannung des Motors.
    CalBemf = 0x19,
    /// LRA oder ERM, Bremsfaktor, Regelverstärkung; Bits 1 und 0 aus der Kalibrierung.
    Feedback = 0x1A,
    /// Anlaufverstärkung und erste Schätzung der halben Periode.
    Control1 = 0x1B,
}

const MODE_RTP: u8 = 0x05;
const MODE_CALIBRATE: u8 = 0x07;
const MODE_STANDBY: u8 = 0x40;

/// 1,8 Vrms (Vybronics 2-1) bei 240 Hz, SAMPLE_TIME 300 µs: TI Gleichung 5,
/// 1,8 V · √(1 − (4 · 300 µs + 300 µs) · 240 Hz) / 20,58 mV = 70.
const RATED_VOLTAGE: u8 = 70;
/// Höchstens 1,85 Vrms Sinus (Vybronics 2-2), also 2,616 V Spitze: TI Gleichung 9,
/// 2,616 V / 21,22 mV, abgerundet.
const OD_CLAMP: u8 = 123;
/// LRA (Bit 7), Bremsfaktor 2 und Regelverstärkung 2 (TI 8.5.6, Schritt 3b und 3c).
const FEEDBACK: u8 = 0b1010_1000;
/// STARTUP_BOOST wie ab Werk; halbe Periode bei 240 Hz = 2,08 ms, DRIVE_TIME
/// (2,08 − 0,5) / 0,1 = 16 (TI Tabelle 24).
const CONTROL1: u8 = 0x80 | 16;
/// Volle Stärke in RTP; das Signal geht mit Vorzeichen ein (Vorgabe DATA_FORMAT_RTP = 0).
const FULL_SCALE: u8 = 0x7F;

/// So lange bremst der Treiber nach einem Puls, bevor er in den Standby geht: Der Motor
/// braucht ungebremst höchstens 60 ms bis auf die Hälfte (Vybronics 4-6). Kürzer als
/// [`crate::feedback::START_GAP_MS`], damit vor dem ersten Ton Ruhe ist.
pub const BRAKE_MS: u32 = 100;

/// Abfrageabstand und Höchstdauer der Kalibrierung. AUTO_CAL_TIME bleibt auf der
/// Vorgabe 2, also 500 bis 700 ms (TI Tabelle 27).
const CALIBRATION_POLL_MS: u32 = 10;
const CALIBRATION_POLLS: u32 = 100;

/// DIAG_RESULT, OVER_TEMP und OC_DETECT in [`Reg::Status`].
const STATUS_FAULT: u8 = 0b0000_1011;

/// Ergebnis der Kalibrierung: 0x18, 0x19 und die Bits 1 und 0 von 0x1A.
pub type Calibration = [u8; 3];
/// Vorgabewerte des Chips (TI Tabelle 3), solange nichts gespeichert ist.
pub const UNCALIBRATED: Calibration = [0x0C, 0x6C, 2];

/// Zugriff auf die Register des DRV2605L.
pub trait RegisterBus {
    /// Fehler des Busses.
    type Error;
    /// Liest ein Register.
    ///
    /// # Errors
    /// Der Bus antwortet nicht.
    fn read(&mut self, reg: Reg) -> Result<u8, Self::Error>;
    /// Schreibt genau dieses eine Register.
    ///
    /// # Errors
    /// Der Bus antwortet nicht.
    fn write(&mut self, reg: Reg, value: u8) -> Result<(), Self::Error>;
}

/// Warum die Kalibrierung nichts geliefert hat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibrationError<E> {
    /// Eine Aufnahme läuft; es wurde nichts geschrieben.
    Recording,
    /// Nicht fertig geworden.
    Timeout,
    /// Der Chip meldet einen Fehler (Status): Motor fehlt, Kurzschluss oder kein Ergebnis.
    Fault(u8),
    /// Der Bus antwortet nicht.
    Bus(E),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drive {
    Standby,
    /// Treibt oder treibt womöglich: gilt schon vor dem ersten Schreiben.
    On,
    /// Stärke 0, der Treiber bremst seit diesem Zeitpunkt.
    Braking(u32),
}

/// Der Haptik-Treiber.
#[derive(Clone, Copy, Debug)]
pub struct Haptics {
    drive: Drive,
    recording: bool,
    calibration: Calibration,
}

impl Haptics {
    /// Hält den Motor an, stellt den Treiber auf den LRA ein und lässt ihn im Standby.
    /// Der Chip behält seine Register über einen Neustart des ESP32.
    ///
    /// # Errors
    /// Der Bus antwortet nicht.
    pub fn init<B: RegisterBus>(bus: &mut B, calibration: Calibration) -> Result<Self, B::Error> {
        let mut haptics = Self {
            drive: Drive::On,
            recording: false,
            calibration,
        };
        haptics.standby(bus)?;
        haptics.configure(bus)?;
        Ok(haptics)
    }

    fn configure<B: RegisterBus>(&self, bus: &mut B) -> Result<(), B::Error> {
        let [comp, bemf, gain] = self.calibration;
        bus.write(Reg::RtpInput, 0)?;
        bus.write(Reg::RatedVoltage, RATED_VOLTAGE)?;
        bus.write(Reg::OdClamp, OD_CLAMP)?;
        bus.write(Reg::CalComp, comp)?;
        bus.write(Reg::CalBemf, bemf)?;
        bus.write(Reg::Feedback, FEEDBACK | (gain & 0b11))?;
        bus.write(Reg::Control1, CONTROL1)
    }

    /// Hält den Motor sofort an, ohne Bremsen.
    ///
    /// # Errors
    /// Der Bus antwortet nicht; der nächste Aufruf versucht es erneut.
    pub fn standby<B: RegisterBus>(&mut self, bus: &mut B) -> Result<(), B::Error> {
        if self.drive != Drive::Standby {
            bus.write(Reg::Mode, MODE_STANDBY)?;
            self.drive = Drive::Standby;
        }
        Ok(())
    }

    /// Sperrt den Motor für die Dauer einer Aufnahme und hält ihn an.
    ///
    /// # Errors
    /// Der Bus antwortet nicht; die Sperre gilt trotzdem, [`Self::poll`] hält ihn dann an.
    pub fn set_recording<B: RegisterBus>(
        &mut self,
        bus: &mut B,
        recording: bool,
    ) -> Result<(), B::Error> {
        self.recording = recording;
        if recording { self.standby(bus) } else { Ok(()) }
    }

    /// Setzt „Motor an“ oder „aus“ um; alle paar Millisekunden aufrufen. Schreibt nur bei
    /// einem Wechsel.
    ///
    /// # Errors
    /// Der Bus antwortet nicht. Ein Puls entfällt dann, das Anhalten wird wiederholt.
    pub fn poll<B: RegisterBus>(
        &mut self,
        bus: &mut B,
        motor: bool,
        now_ms: u32,
    ) -> Result<(), B::Error> {
        if self.recording {
            return self.standby(bus);
        }
        match (self.drive, motor) {
            (Drive::Standby | Drive::Braking(_), true) => {
                self.drive = Drive::On;
                bus.write(Reg::Mode, MODE_RTP)?;
                bus.write(Reg::RtpInput, FULL_SCALE)
            }
            (Drive::On, false) => {
                bus.write(Reg::RtpInput, 0)?;
                self.drive = Drive::Braking(now_ms);
                Ok(())
            }
            (Drive::Braking(since), false) if now_ms.wrapping_sub(since) >= BRAKE_MS => {
                self.standby(bus)
            }
            _ => Ok(()),
        }
    }

    /// Auto-Kalibrierung (TI 8.5.6), der Motor läuft dabei bis zu 0,7 s. Einmal je Gerät
    /// nach dem Einbau; das Ergebnis speichert der Aufrufer und gibt es [`Self::init`] mit.
    ///
    /// # Errors
    /// Siehe [`CalibrationError`]; es gelten dann wieder die bisherigen Werte.
    pub fn calibrate<B: RegisterBus>(
        &mut self,
        bus: &mut B,
        delay_ms: impl FnMut(u32),
    ) -> Result<Calibration, CalibrationError<B::Error>> {
        if self.recording {
            return Err(CalibrationError::Recording);
        }
        self.drive = Drive::On;
        let result = run_calibration(bus, delay_ms);
        self.standby(bus).map_err(CalibrationError::Bus)?;
        match result {
            Ok(calibration) => self.calibration = calibration,
            Err(_) => self.configure(bus).map_err(CalibrationError::Bus)?,
        }
        result
    }
}

fn run_calibration<B: RegisterBus>(
    bus: &mut B,
    mut delay_ms: impl FnMut(u32),
) -> Result<Calibration, CalibrationError<B::Error>> {
    use CalibrationError::{Bus, Fault, Timeout};
    bus.write(Reg::Mode, MODE_CALIBRATE).map_err(Bus)?;
    bus.write(Reg::Go, 1).map_err(Bus)?;
    let mut polls = 0;
    while bus.read(Reg::Go).map_err(Bus)? & 1 != 0 {
        if polls == CALIBRATION_POLLS {
            bus.write(Reg::Go, 0).map_err(Bus)?;
            return Err(Timeout);
        }
        polls += 1;
        delay_ms(CALIBRATION_POLL_MS);
    }
    let status = bus.read(Reg::Status).map_err(Bus)?;
    if status & STATUS_FAULT != 0 {
        return Err(Fault(status));
    }
    Ok([
        bus.read(Reg::CalComp).map_err(Bus)?,
        bus.read(Reg::CalBemf).map_err(Bus)?,
        bus.read(Reg::Feedback).map_err(Bus)? & 0b11,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feedback::{Cue, LedBase, Player, START_GAP_MS, pattern_len_ms};
    use std::vec::Vec;

    /// Simulierter Chip: merkt sich Register und Schreibzugriffe.
    struct Chip {
        regs: [u8; 0x23],
        writes: Vec<(u8, u8)>,
        fail: bool,
        /// Abfragen von GO bis zum Ende der Kalibrierung und deren Ergebnis.
        go_polls: u32,
        status: u8,
    }

    impl Chip {
        fn new() -> Self {
            let mut regs = [0; 0x23];
            regs[0x01] = 0x40;
            regs[0x1E] = 0x20;
            Self {
                regs,
                writes: Vec::new(),
                fail: false,
                go_polls: 60,
                status: 0xE0,
            }
        }

        fn vibrates(&self) -> bool {
            match self.regs[0x01] {
                0x05 => self.regs[0x02] != 0,
                0x07 => self.regs[0x0C] != 0,
                _ => false,
            }
        }
    }

    impl RegisterBus for Chip {
        type Error = ();

        fn read(&mut self, reg: Reg) -> Result<u8, ()> {
            if self.fail {
                return Err(());
            }
            if reg == Reg::Go && self.regs[0x0C] != 0 {
                self.go_polls = self.go_polls.saturating_sub(1);
                if self.go_polls == 0 {
                    self.regs[0x0C] = 0;
                    self.regs[0x18..=0x19].copy_from_slice(&[0x11, 0x77]);
                    self.regs[0x1A] = self.regs[0x1A] & !3 | 1;
                }
            }
            Ok(if reg == Reg::Status {
                self.status
            } else {
                self.regs[reg as usize]
            })
        }

        fn write(&mut self, reg: Reg, value: u8) -> Result<(), ()> {
            // OTP: Register 0x1E Bit 0 wäre unumkehrbar.
            assert_ne!(reg as u8, 0x1E, "Control4 (OTP) geschrieben");
            if self.fail {
                return Err(());
            }
            self.regs[reg as usize] = value;
            self.writes.push((reg as u8, value));
            Ok(())
        }
    }

    fn started() -> (Chip, Haptics) {
        let mut chip = Chip::new();
        let haptics = Haptics::init(&mut chip, UNCALIBRATED).unwrap();
        chip.writes.clear();
        (chip, haptics)
    }

    const ALL_CUES: [Cue; 7] = [
        Cue::RecordingStart,
        Cue::Marker,
        Cue::RecordingSaved,
        Cue::QuestionSent,
        Cue::Error,
        Cue::BatteryLow,
        Cue::KeyClick,
    ];

    /// Spielt ein Muster wie die Firmware alle 10 ms und liefert je Schritt, ob der Motor läuft.
    fn play(chip: &mut Chip, haptics: &mut Haptics, cue: Cue) -> Vec<bool> {
        let mut player = Player::new();
        player.start(cue, 0, false);
        (0..pattern_len_ms(cue) + 200)
            .step_by(10)
            .map(|now| {
                let motor = player.poll(now, LedBase::Off).motor;
                haptics.poll(chip, motor, now).unwrap();
                chip.vibrates()
            })
            .collect()
    }

    #[test]
    fn init_stops_a_running_motor_first_and_sets_up_the_lra() {
        let mut chip = Chip::new();
        (chip.regs[0x01], chip.regs[0x02]) = (0x05, 0x7F);
        Haptics::init(&mut chip, [0x11, 0x77, 1]).unwrap();
        assert_eq!(
            chip.writes,
            [
                (0x01, 0x40),
                (0x02, 0x00),
                (0x16, 0x46),
                (0x17, 0x7B),
                (0x18, 0x11),
                (0x19, 0x77),
                (0x1A, 0xA9),
                (0x1B, 0x90),
            ]
        );
    }

    #[test]
    fn voltages_stay_within_the_motor_datasheet() {
        let f = 240.0_f64;
        let rated = 0.02058 * f64::from(RATED_VOLTAGE) / (1.0 - (4.0 * 300e-6 + 300e-6) * f).sqrt();
        assert!((rated - 1.8).abs() < 0.02, "{rated} Vrms");
        let peak = 0.02122 * f64::from(OD_CLAMP);
        assert!(peak <= 1.85 * 2.0_f64.sqrt(), "{peak} V");
        let drive_ms = f64::from(CONTROL1 & 0x1F) * 0.1 + 0.5;
        assert!((drive_ms - 500.0 / f).abs() <= 0.05, "{drive_ms} ms");
    }

    #[test]
    fn patterns_become_register_writes() {
        let (mut chip, mut haptics) = started();
        let ran = play(&mut chip, &mut haptics, Cue::RecordingSaved);
        assert_eq!(ran.iter().filter(|on| **on).count() * 10, 120);
        assert_eq!(
            chip.writes,
            [
                (0x01, 0x05),
                (0x02, 0x7F),
                (0x02, 0x00),
                (0x01, 0x05),
                (0x02, 0x7F),
                (0x02, 0x00),
                (0x01, 0x40),
            ]
        );
    }

    #[test]
    fn every_pattern_ends_in_standby() {
        for cue in ALL_CUES {
            let (mut chip, mut haptics) = started();
            play(&mut chip, &mut haptics, cue);
            assert_eq!(chip.regs[0x01], 0x40, "{cue:?}");
        }
        const { assert!(BRAKE_MS < START_GAP_MS as u32) };
    }

    #[test]
    fn motor_never_runs_while_recording() {
        for cue in ALL_CUES {
            let (mut chip, mut haptics) = started();
            haptics.set_recording(&mut chip, true).unwrap();
            // Der Spieler läuft absichtlich ohne `quiet`: Die Sperre muss hier greifen.
            let ran = play(&mut chip, &mut haptics, cue);
            assert!(ran.iter().all(|on| !on), "{cue:?}");
            assert_eq!(chip.writes, [], "{cue:?}");
        }
    }

    #[test]
    fn recording_stops_a_running_motor_at_once() {
        let (mut chip, mut haptics) = started();
        haptics.poll(&mut chip, true, 0).unwrap();
        assert!(chip.vibrates());
        haptics.set_recording(&mut chip, true).unwrap();
        assert!(!chip.vibrates());
        // Nach der Aufnahme geht es wieder.
        haptics.set_recording(&mut chip, false).unwrap();
        haptics.poll(&mut chip, true, 10).unwrap();
        assert!(chip.vibrates());
    }

    #[test]
    fn stopping_is_repeated_after_a_bus_error() {
        let (mut chip, mut haptics) = started();
        haptics.poll(&mut chip, true, 0).unwrap();
        chip.fail = true;
        assert!(haptics.set_recording(&mut chip, true).is_err());
        assert!(haptics.poll(&mut chip, false, 10).is_err());
        chip.fail = false;
        haptics.poll(&mut chip, false, 20).unwrap();
        assert!(!chip.vibrates());
    }

    #[test]
    fn calibration_returns_values_and_ends_in_standby() {
        let (mut chip, mut haptics) = started();
        let mut waited = 0;
        let result = haptics.calibrate(&mut chip, |ms| waited += ms);
        assert_eq!(result, Ok([0x11, 0x77, 1]));
        assert!((500..700).contains(&waited));
        assert_eq!(chip.writes, [(0x01, 0x07), (0x0C, 0x01), (0x01, 0x40)]);
    }

    #[test]
    fn failed_calibration_restores_the_old_values() {
        for (go_polls, status, expected) in [
            (60, 0xE8, CalibrationError::Fault(0xE8)),
            (u32::MAX, 0xE0, CalibrationError::Timeout),
        ] {
            let (mut chip, mut haptics) = started();
            (chip.go_polls, chip.status) = (go_polls, status);
            assert_eq!(haptics.calibrate(&mut chip, |_| ()), Err(expected));
            assert_eq!(chip.regs[0x01], 0x40);
            assert_eq!(chip.regs[0x0C], 0);
            assert_eq!(chip.regs[0x18..=0x1A], [0x0C, 0x6C, 0xAA]);
        }
    }

    #[test]
    fn no_calibration_while_recording() {
        let (mut chip, mut haptics) = started();
        haptics.set_recording(&mut chip, true).unwrap();
        assert_eq!(
            haptics.calibrate(&mut chip, |_| ()),
            Err(CalibrationError::Recording)
        );
        assert_eq!(chip.writes, []);
    }

    #[test]
    fn otp_register_is_never_touched() {
        // Der simulierte Chip bricht bei 0x1E ab; hier laufen alle Wege einmal durch.
        let (mut chip, mut haptics) = started();
        for cue in ALL_CUES {
            play(&mut chip, &mut haptics, cue);
        }
        haptics.calibrate(&mut chip, |_| ()).unwrap();
        haptics.set_recording(&mut chip, true).unwrap();
        assert!(chip.writes.iter().all(|(reg, _)| *reg != 0x1E));
        assert_eq!(chip.regs[0x1E], 0x20);
    }
}
