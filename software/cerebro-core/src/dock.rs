//! Weckimpuls des Docks (Hardware Rev K): Erscheint VBUS, zieht die Zusatzplatine
//! GPIO2 (RUNTER) für 0,12 bis 0,20 s auf LOW, weil GPIO43 nicht aus dem Deep-Sleep
//! wecken kann. Für die Bedienung ist das kein Tastendruck.

use crate::ui::gestures::DEBOUNCE_MS;

/// Längste Dauer des Weckimpulses (gerechnet, `hardware/rev-k/README.md` Abschnitt 4).
pub const PULSE_MAX_MS: u64 = 200;

/// Verwirft den Druck auf RUNTER, der mit VBUS zusammen erscheint.
#[derive(Clone, Copy, Debug)]
pub struct WakePulseFilter {
    vbus: bool,
    /// Letzte steigende Flanke von VBUS.
    rise_ms: Option<u64>,
    down: bool,
    down_since_ms: u64,
    discard: bool,
}

impl WakePulseFilter {
    /// Startet mit dem ersten Messwert; schon anliegendes VBUS ist keine Flanke.
    #[must_use]
    pub const fn new(vbus: bool) -> Self {
        Self {
            vbus,
            rise_ms: None,
            down: false,
            down_since_ms: 0,
            discard: false,
        }
    }

    /// Nimmt die Rohpegel (`down`: GPIO2 LOW) und liefert, ob RUNTER als gedrückt
    /// gilt. Vor der Gestenerkennung aufrufen, bei jeder Abfrage der Tasten.
    pub fn update(&mut self, vbus: bool, down: bool, now_ms: u64) -> bool {
        if vbus && !self.vbus {
            self.rise_ms = Some(now_ms);
        }
        if down && !self.down {
            self.down_since_ms = now_ms;
        }
        // GPIO2 kann kurz vor GPIO43 kippen. Mehr als die Entprellzeit wäre zu viel: Dann
        // gilt die Taste schon als gedrückt, und das Verwerfen sähe wie Loslassen aus.
        let from_dock = self.rise_ms.is_some_and(|rise| {
            self.down_since_ms + DEBOUNCE_MS >= rise && self.down_since_ms <= rise + PULSE_MAX_MS
        });
        // Bis zum Loslassen, auch wenn der Impuls länger ausfällt als gerechnet.
        self.discard = down && (self.discard || from_dock);
        self.vbus = vbus;
        self.down = down;
        down && !self.discard
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::gestures::{KeyEvent, Recognizer};
    use crate::ui::input::{Button, Gesture};
    use std::vec::Vec;

    /// Tastet alle 10 ms ab wie die Firmware; `vbus` und `down` als (von, bis) in ms.
    fn run(vbus: &[(u64, u64)], down: &[(u64, u64)]) -> Vec<KeyEvent> {
        let on = |spans: &[(u64, u64)], t| spans.iter().any(|&(a, b)| (a..b).contains(&t));
        let mut filter = WakePulseFilter::new(on(vbus, 0));
        let mut recognizer = Recognizer::new();
        let mut out = Vec::new();
        for now in (0..3_000).step_by(10) {
            let pressed = filter.update(on(vbus, now), on(down, now), now);
            recognizer.update([false, pressed, false], now, &mut |event| out.push(event));
        }
        out
    }

    const SHORT: KeyEvent = KeyEvent::Gesture(Gesture::short(Button::Down));

    #[test]
    fn wake_pulse_is_no_key_press() {
        for len in [120, 160, 200] {
            assert_eq!(run(&[(500, 3_000)], &[(500, 500 + len)]), [], "{len} ms");
        }
    }

    #[test]
    fn pulse_seen_before_vbus_is_discarded_too() {
        // GPIO2 fällt, bevor der Teiler an GPIO43 die HIGH-Schwelle erreicht.
        for lead in [10, 20, 30] {
            assert_eq!(run(&[(500, 3_000)], &[(500 - lead, 650)]), [], "{lead} ms");
        }
    }

    #[test]
    fn bouncing_contacts_are_discarded() {
        let vbus = [(500, 520), (540, 560), (600, 3_000)];
        let down = [(500, 620), (640, 800)];
        assert_eq!(run(&vbus, &down), []);
    }

    #[test]
    fn real_presses_survive() {
        // Ohne VBUS-Flanke: ohne Dock, im Dock und beim Herausnehmen.
        assert_eq!(run(&[], &[(500, 650)]), [SHORT]);
        assert_eq!(run(&[(0, 3_000)], &[(20, 170)]), [SHORT]);
        assert_eq!(run(&[(0, 500)], &[(500, 650)]), [SHORT]);
        // Kurz vor und kurz nach dem Impuls.
        assert_eq!(run(&[(500, 3_000)], &[(400, 650)]), [SHORT]);
        assert_eq!(run(&[(500, 3_000)], &[(500, 650), (710, 860)]), [SHORT]);
    }
}
