//! Rückmeldemuster aus Spezifikation 3.3 (Vibration, Status-LED, Ton).
//!
//! Die Muster sind Zeitfolgen aus Schritten. Der [`Player`] sagt zu jedem
//! Zeitpunkt, was Motor, LED und Ton tun sollen; die Firmware setzt das nur noch
//! auf die Pins um. Regeln, die hier erzwungen werden:
//! - Während einer Aufnahme laufen weder Motor noch Ton (`quiet`).
//! - Die LED bleibt währenddessen an ([`LedBase::On`]), auch wenn ein Muster sie ausschalten will.
//! - Der Startpuls der Aufnahme endet mindestens [`START_GAP_MS`] vor dem
//!   Aufnahmebeginn; die Firmware beginnt erst nach [`Cue::RecordingStart`]. Bis
//!   dahin ersetzt kein anderes Muster das Startmuster.

/// Mindestabstand zwischen Ende des Startpulses und Aufnahmebeginn.
pub const START_GAP_MS: u16 = 150;

/// Anlass einer Rückmeldung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// Aufnahme startet (danach erst aufnehmen, siehe [`pattern_len_ms`]).
    RecordingStart,
    /// Marker gesetzt.
    Marker,
    /// Aufnahme gespeichert.
    RecordingSaved,
    /// Frage gesendet.
    QuestionSent,
    /// Fehler: keine Karte, Karte voll, kein WLAN bei Frage.
    Error,
    /// Akku unter 15 % beim Aufwachen.
    BatteryLow,
    /// Tastendruck außerhalb einer Aufnahme.
    KeyClick,
}

impl Cue {
    /// Anlass aus dem Konsolennamen (`start`, `marker`, `gespeichert`, `frage`, `fehler`, `akku`, `klick`).
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.trim() {
            "start" => Self::RecordingStart,
            "marker" => Self::Marker,
            "gespeichert" => Self::RecordingSaved,
            "frage" => Self::QuestionSent,
            "fehler" => Self::Error,
            "akku" => Self::BatteryLow,
            "klick" => Self::KeyClick,
            _ => return None,
        })
    }
}

/// Töne, die der Codec spielt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Kurzer Ton beim Aufnahmestart.
    Start,
    /// Fehlerton.
    Error,
}

/// Ein Schritt eines Musters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// Dauer in Millisekunden.
    pub ms: u16,
    /// Motor an.
    pub motor: bool,
    /// LED erzwingen (`Some(true)` an, `Some(false)` aus) oder Grundzustand (`None`).
    pub led: Option<bool>,
    /// Ton, der zu Beginn des Schritts startet.
    pub tone: Option<Tone>,
}

const fn s(ms: u16, motor: bool, led: Option<bool>, tone: Option<Tone>) -> Step {
    Step {
        ms,
        motor,
        led,
        tone,
    }
}

const START: [Step; 2] = [
    s(80, true, Some(true), Some(Tone::Start)),
    s(START_GAP_MS, false, Some(true), None),
];
const MARKER: [Step; 3] = [
    s(80, false, Some(false), None),
    s(80, false, None, None),
    s(80, false, Some(false), None),
];
const SAVED: [Step; 3] = [
    s(60, true, None, None),
    s(60, false, None, None),
    s(60, true, None, None),
];
const QUESTION: [Step; 1] = [s(60, true, None, None)];
const ERROR: [Step; 7] = [
    s(400, true, None, Some(Tone::Error)),
    s(100, false, Some(true), None),
    s(100, false, Some(false), None),
    s(100, false, Some(true), None),
    s(100, false, Some(false), None),
    s(100, false, Some(true), None),
    s(100, false, Some(false), None),
];
const BATTERY: [Step; 5] = [
    s(60, true, None, None),
    s(100, false, None, None),
    s(60, true, None, None),
    s(100, false, None, None),
    s(60, true, None, None),
];
const CLICK: [Step; 1] = [s(20, true, None, None)];

/// Muster zu einem Anlass.
#[must_use]
pub const fn pattern(cue: Cue) -> &'static [Step] {
    match cue {
        Cue::RecordingStart => &START,
        Cue::Marker => &MARKER,
        Cue::RecordingSaved => &SAVED,
        Cue::QuestionSent => &QUESTION,
        Cue::Error => &ERROR,
        Cue::BatteryLow => &BATTERY,
        Cue::KeyClick => &CLICK,
    }
}

/// Gesamtdauer eines Musters in Millisekunden.
#[must_use]
pub fn pattern_len_ms(cue: Cue) -> u32 {
    pattern(cue).iter().map(|st| u32::from(st.ms)).sum()
}

/// Grundzustand der LED außerhalb von Mustern.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LedBase {
    /// Aus.
    #[default]
    Off,
    /// Dauerlicht, solange aufgenommen wird; kein Muster schaltet es aus.
    On,
    /// Blinkt bis zur Antwort auf eine Frage (500 ms an, 500 ms aus).
    Blink,
}

impl LedBase {
    /// Pegel zum Zeitpunkt `now_ms`.
    #[must_use]
    pub const fn level(self, now_ms: u32) -> bool {
        match self {
            Self::Off => false,
            Self::On => true,
            Self::Blink => (now_ms / 500).is_multiple_of(2),
        }
    }
}

/// Was Motor, LED und Ton jetzt tun sollen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// Motor an.
    pub motor: bool,
    /// LED.
    pub led: bool,
    /// Ton, der mit diesem Aufruf neu startet (nur einmal je Schritt).
    pub tone: Option<Tone>,
    /// Ein Muster läuft noch.
    pub active: bool,
}

/// Spielt ein Muster ab. Aufruf von `poll` alle paar Millisekunden.
#[derive(Debug, Default)]
pub struct Player {
    steps: &'static [Step],
    /// `steps` ist das Startmuster der Aufnahme.
    starting: bool,
    start_ms: u32,
    quiet: bool,
    tone_sent: Option<usize>,
}

impl Player {
    /// Leerer Spieler.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            steps: &[],
            starting: false,
            start_ms: 0,
            quiet: false,
            tone_sent: None,
        }
    }

    /// Startet ein Muster und ersetzt ein laufendes, außer dem Startmuster der Aufnahme.
    /// `quiet`: Aufnahme läuft, Motor und Ton bleiben aus.
    // shortcut: kein Vorrang unter Mustern, ein neues ersetzt das laufende; erst nötig, wenn Fehlermuster von Klicks verdrängt werden
    pub fn start(&mut self, cue: Cue, now_ms: u32, quiet: bool) {
        // Direkt nach dem Startmuster beginnt die Aufnahme: Ein Puls davor schwänge hinein.
        if self.starting
            && cue != Cue::RecordingStart
            && now_ms.wrapping_sub(self.start_ms) < pattern_len_ms(Cue::RecordingStart)
        {
            return;
        }
        self.starting = cue == Cue::RecordingStart;
        self.steps = pattern(cue);
        self.start_ms = now_ms;
        self.quiet = quiet;
        self.tone_sent = None;
    }

    /// Zustand zum Zeitpunkt `now_ms`; `base` ist der Grundzustand der LED.
    pub fn poll(&mut self, now_ms: u32, base: LedBase) -> Output {
        let mut out = Output {
            led: base.level(now_ms),
            ..Output::default()
        };
        let mut t = now_ms.wrapping_sub(self.start_ms);
        for (i, step) in self.steps.iter().enumerate() {
            let len = u32::from(step.ms);
            if t < len {
                out.active = true;
                if !self.quiet {
                    out.motor = step.motor;
                    if self.tone_sent != Some(i) {
                        out.tone = step.tone;
                        self.tone_sent = Some(i);
                    }
                }
                if let Some(led) = step.led {
                    out.led = led || base == LedBase::On;
                }
                return out;
            }
            t -= len;
        }
        self.steps = &[];
        self.starting = false;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(cue: Cue, quiet: bool, base: LedBase) -> Vec<Output> {
        let mut p = Player::new();
        p.start(cue, 1000, quiet);
        let mut v = Vec::new();
        let mut t = 1000;
        while t < 1000 + pattern_len_ms(cue) + 50 {
            v.push(p.poll(t, base));
            t += 10;
        }
        v
    }

    #[test]
    fn start_pulse_is_80_ms_then_150_ms_gap() {
        let o = run(Cue::RecordingStart, false, LedBase::Off);
        let motor_ms = o.iter().filter(|x| x.motor).count() * 10;
        assert_eq!(motor_ms, 80);
        // Nach dem Motor noch mindestens 150 ms Muster, bevor die Aufnahme beginnt.
        let last_motor = o.iter().rposition(|x| x.motor).unwrap();
        let last_active = o.iter().rposition(|x| x.active).unwrap();
        assert!((last_active - last_motor) * 10 >= usize::from(START_GAP_MS) - 10);
        assert_eq!(pattern_len_ms(Cue::RecordingStart), 230);
        assert!(o[0].led && o[0].tone == Some(Tone::Start));
    }

    #[test]
    fn cue_names_from_console() {
        assert_eq!(Cue::parse("fehler"), Some(Cue::Error));
        assert_eq!(Cue::parse(" klick "), Some(Cue::KeyClick));
        assert_eq!(Cue::parse("nix"), None);
    }

    #[test]
    fn tone_is_reported_once() {
        let o = run(Cue::Error, false, LedBase::Off);
        assert_eq!(o.iter().filter(|x| x.tone.is_some()).count(), 1);
    }

    #[test]
    fn quiet_blocks_motor_and_tone_but_not_led() {
        for cue in [
            Cue::Error,
            Cue::BatteryLow,
            Cue::RecordingSaved,
            Cue::KeyClick,
            Cue::Marker,
        ] {
            let o = run(cue, true, LedBase::On);
            assert!(o.iter().all(|x| !x.motor && x.tone.is_none()), "{cue:?}");
        }
    }

    #[test]
    fn led_never_goes_off_while_recording() {
        for cue in [
            Cue::RecordingStart,
            Cue::Marker,
            Cue::RecordingSaved,
            Cue::QuestionSent,
            Cue::Error,
            Cue::BatteryLow,
            Cue::KeyClick,
        ] {
            for quiet in [true, false] {
                let o = run(cue, quiet, LedBase::On);
                assert!(o.iter().all(|x| x.led), "{cue:?}");
            }
        }
    }

    #[test]
    fn nothing_replaces_the_start_pattern() {
        // Ein Klick oder die Akkuwarnung kurz vor dem Aufnahmebeginn schwänge in die Aufnahme nach.
        for cue in [Cue::KeyClick, Cue::BatteryLow] {
            let mut p = Player::new();
            p.start(Cue::RecordingStart, 0, false);
            assert!(p.poll(0, LedBase::Off).motor);
            p.start(cue, 200, false);
            for t in (200..230).step_by(10) {
                let o = p.poll(t, LedBase::Off);
                assert!(o.led && !o.motor, "{cue:?} bei {t} ms");
            }
            // Danach geht es wieder, auch ohne Abfrage dazwischen.
            p.start(cue, 230, false);
            assert!(p.poll(230, LedBase::Off).motor, "{cue:?}");
        }
    }

    #[test]
    fn marker_has_no_motor_in_any_mode() {
        assert!(
            pattern(Cue::Marker)
                .iter()
                .all(|st| !st.motor && st.tone.is_none())
        );
    }

    #[test]
    fn error_is_400_ms_motor_and_three_fast_blinks() {
        let o = run(Cue::Error, false, LedBase::Off);
        assert_eq!(o.iter().filter(|x| x.motor).count() * 10, 400);
        let mut blinks = 0;
        let mut prev = false;
        for x in &o {
            if x.led && !prev {
                blinks += 1;
            }
            prev = x.led;
        }
        assert_eq!(blinks, 3);
    }

    #[test]
    fn saved_is_two_60_ms_pulses() {
        let o = run(Cue::RecordingSaved, false, LedBase::Off);
        let mut pulses = 0;
        let mut prev = false;
        for x in &o {
            if x.motor && !prev {
                pulses += 1;
            }
            prev = x.motor;
        }
        assert_eq!(pulses, 2);
        assert_eq!(o.iter().filter(|x| x.motor).count() * 10, 120);
    }

    #[test]
    fn battery_low_is_three_pulses() {
        let o = run(Cue::BatteryLow, false, LedBase::Off);
        let mut pulses = 0;
        let mut prev = false;
        for x in &o {
            if x.motor && !prev {
                pulses += 1;
            }
            prev = x.motor;
        }
        assert_eq!(pulses, 3);
    }

    #[test]
    fn click_is_20_ms_and_idle_returns_base_led() {
        let o = run(Cue::KeyClick, false, LedBase::Off);
        assert_eq!(o.iter().filter(|x| x.motor).count() * 10, 20);
        let mut p = Player::new();
        assert_eq!(
            p.poll(5, LedBase::On),
            Output {
                motor: false,
                led: true,
                tone: None,
                active: false
            }
        );
    }

    #[test]
    fn blink_base_alternates_every_500_ms() {
        assert!(LedBase::Blink.level(0));
        assert!(!LedBase::Blink.level(500));
        assert!(LedBase::Blink.level(1000));
        assert!(!LedBase::Off.level(0) && LedBase::On.level(0));
    }

    #[test]
    fn clock_wraparound_is_safe() {
        let mut p = Player::new();
        p.start(Cue::KeyClick, u32::MAX - 5, false);
        assert!(p.poll(u32::MAX, LedBase::Off).motor);
        assert!(!p.poll(30, LedBase::Off).active);
    }
}
