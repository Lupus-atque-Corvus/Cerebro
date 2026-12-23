//! Einschaltlogik (Spezifikation 4, Punkt 4): wann fährt das Gerät herunter?
//!
//! Das Herunterfahren selbst (GPIO17 freigeben, Deep-Sleep) kommt mit F8;
//! hier steht nur die Entscheidung, damit sie testbar ist.

use crate::ui::data::PowerSwitch;

/// Im Modus `taster`: PWR so lange halten, dann Ausschalten.
pub const BUTTON_HOLD_MS: u64 = 2_000;
/// Im Modus `schieber`: PWR so lange „losgelassen“, dann Ausschalten.
pub const SLIDER_RELEASE_MS: u64 = 200;

/// Beobachtet PWR (GPIO18, gedrückt = LOW).
#[derive(Clone, Copy, Debug, Default)]
pub struct PowerWatch {
    /// Seit wann PWR im aktuellen Zustand ist.
    since_ms: u64,
    pressed: bool,
    /// Mindestens einmal gedrückt gesehen. Der Schieber löst erst danach aus;
    /// sonst führte ein falsch gewählter Modus beim Start sofort zum Abschalten.
    armed: bool,
    fired: bool,
    /// Modus des letzten Aufrufs. Ein Wechsel (Einstellungsseite) beginnt neu:
    /// Drücken im alten Modus scharf zu zählen, löste sonst beim Umschalten auf
    /// `schieber` sofort das Abschalten aus.
    mode: Option<PowerSwitch>,
}

impl PowerWatch {
    /// Startet die Beobachtung mit dem ersten Messwert.
    #[must_use]
    pub const fn new(pressed: bool, now_ms: u64) -> Self {
        Self {
            since_ms: now_ms,
            pressed,
            armed: pressed,
            fired: false,
            mode: None,
        }
    }

    /// Nimmt einen Messwert (`pressed`: PWR gedrückt, also LOW). `true`, genau
    /// einmal je Vorgang, wenn das Gerät herunterfahren soll.
    pub fn update(&mut self, mode: PowerSwitch, pressed: bool, now_ms: u64) -> bool {
        if self.mode.is_some_and(|old| old != mode) {
            *self = Self::new(pressed, now_ms);
        }
        self.mode = Some(mode);
        if pressed != self.pressed {
            self.pressed = pressed;
            self.since_ms = now_ms;
            self.fired = false;
            self.armed |= pressed;
        }
        let stable_ms = now_ms.saturating_sub(self.since_ms);
        let due = match mode {
            PowerSwitch::Button => self.pressed && stable_ms >= BUTTON_HOLD_MS,
            PowerSwitch::Slider => self.armed && !self.pressed && stable_ms >= SLIDER_RELEASE_MS,
        };
        let fire = due && !self.fired;
        self.fired |= due;
        fire
    }
}

/// Taste, deren LOW-Pegel das heruntergefahrene Gerät weckt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeButton {
    /// PWR oder Schieber (GPIO18).
    Power,
    /// RUNTER (GPIO2), auch der Weckimpuls des Docks.
    Down,
}

/// Wählt die Wecktaste beim Herunterfahren (`pressed`: PWR liegt auf LOW). Steht der
/// Schieber noch auf EIN (leerer Akku), weckte GPIO18 sofort wieder und entlüde die Zelle
/// in einer Neustart-Schleife.
#[must_use]
pub fn wake_button(mode: PowerSwitch, pressed: bool) -> WakeButton {
    match (mode, pressed) {
        (PowerSwitch::Slider, true) => WakeButton::Down,
        _ => WakeButton::Power,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_left_on_does_not_wake_again_at_once() {
        assert_eq!(wake_button(PowerSwitch::Slider, true), WakeButton::Down);
        assert_eq!(wake_button(PowerSwitch::Slider, false), WakeButton::Power);
        // Unmodifiziertes Board: PWR ist beim Halten noch LOW, RUNTER gibt es nicht.
        assert_eq!(wake_button(PowerSwitch::Button, true), WakeButton::Power);
        assert_eq!(wake_button(PowerSwitch::Button, false), WakeButton::Power);
    }

    #[test]
    fn button_mode_needs_two_seconds_of_hold() {
        let mut watch = PowerWatch::new(false, 0);
        assert!(!watch.update(PowerSwitch::Button, true, 100));
        assert!(!watch.update(PowerSwitch::Button, true, 2_099));
        assert!(watch.update(PowerSwitch::Button, true, 2_100));
        assert!(!watch.update(PowerSwitch::Button, true, 3_000)); // nur einmal
    }

    #[test]
    fn button_mode_short_press_does_nothing() {
        let mut watch = PowerWatch::new(false, 0);
        assert!(!watch.update(PowerSwitch::Button, true, 100));
        assert!(!watch.update(PowerSwitch::Button, false, 900));
        assert!(!watch.update(PowerSwitch::Button, false, 5_000));
    }

    #[test]
    fn slider_mode_fires_after_release_of_200_ms() {
        let mut watch = PowerWatch::new(true, 0);
        assert!(!watch.update(PowerSwitch::Slider, true, 5_000));
        assert!(!watch.update(PowerSwitch::Slider, false, 5_100));
        assert!(!watch.update(PowerSwitch::Slider, false, 5_299));
        assert!(watch.update(PowerSwitch::Slider, false, 5_300));
        assert!(!watch.update(PowerSwitch::Slider, false, 6_000));
    }

    #[test]
    fn slider_mode_ignores_short_release() {
        let mut watch = PowerWatch::new(true, 0);
        assert!(!watch.update(PowerSwitch::Slider, false, 1_000));
        assert!(!watch.update(PowerSwitch::Slider, false, 1_150));
        assert!(!watch.update(PowerSwitch::Slider, true, 1_190)); // wieder an, bevor 200 ms um sind
        assert!(!watch.update(PowerSwitch::Slider, true, 9_000));
    }

    #[test]
    fn switching_to_slider_does_not_fire_from_earlier_presses() {
        let mut watch = PowerWatch::new(false, 0);
        // Im Taster-Modus gedrückt und losgelassen.
        assert!(!watch.update(PowerSwitch::Button, true, 100));
        assert!(!watch.update(PowerSwitch::Button, false, 900));
        // Einstellung auf `schieber` umgeschaltet, PWR bleibt losgelassen.
        assert!(!watch.update(PowerSwitch::Slider, false, 30_000));
        assert!(!watch.update(PowerSwitch::Slider, false, 31_000));
        // Erst ein Druck im neuen Modus macht scharf.
        assert!(!watch.update(PowerSwitch::Slider, true, 32_000));
        assert!(!watch.update(PowerSwitch::Slider, false, 33_000));
        assert!(watch.update(PowerSwitch::Slider, false, 33_200));
    }

    #[test]
    fn slider_mode_waits_for_first_press_after_start() {
        // Falsch gewählter Modus auf dem unmodifizierten Board: PWR ist beim Start losgelassen.
        let mut watch = PowerWatch::new(false, 0);
        assert!(!watch.update(PowerSwitch::Slider, false, 10_000));
    }
}
