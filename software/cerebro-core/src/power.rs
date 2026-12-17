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
        }
    }

    /// Nimmt einen Messwert (`pressed`: PWR gedrückt, also LOW). `true`, genau
    /// einmal je Vorgang, wenn das Gerät herunterfahren soll.
    pub fn update(&mut self, mode: PowerSwitch, pressed: bool, now_ms: u64) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn slider_mode_waits_for_first_press_after_start() {
        // Falsch gewählter Modus auf dem unmodifizierten Board: PWR ist beim Start losgelassen.
        let mut watch = PowerWatch::new(false, 0);
        assert!(!watch.update(PowerSwitch::Slider, false, 10_000));
    }
}
