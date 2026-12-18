//! Gestenerkennung (F1, Spezifikation 3.2) und virtuelle Tasten der Konsole.
//!
//! [`Recognizer`] bekommt regelmäßig die rohen Pegel der drei Tasten und meldet
//! über einen Rückruf erkannte Gesten. Ablauf je Taste:
//! 1. Entprellen: Ein Pegel gilt erst, wenn er [`DEBOUNCE_MS`] stabil anliegt;
//!    als Zeitpunkt der Flanke zählt der erste Rohwechsel.
//! 2. Drücken kürzer als [`SHORT_MAX_MS`] und Loslassen: kurz.
//! 3. Gehalten bis [`LONG_MIN_MS`]: lang, schon beim Halten (die Rückmeldung
//!    soll nicht erst nach dem Loslassen kommen). Beim Loslassen folgt dann
//!    [`KeyEvent::LongReleased`], gebraucht für Push-to-talk (F6).
//! 4. Zwischen 400 und 600 ms: keine Geste (Spezifikation lässt die Lücke offen).
//! 5. Doppelt: zwei kurze Drücke, der zweite beginnt höchstens
//!    [`DOUBLE_WINDOW_MS`] nach dem Loslassen des ersten. Nur HOCH kennt
//!    „doppelt“ ([`supports_double`]); dort kommt „kurz“ deshalb erst nach
//!    dem Fenster. Bei REC und RUNTER kommt „kurz“ sofort beim Loslassen.

use super::input::{Button, Gesture, Press};

/// Entprellzeit.
pub const DEBOUNCE_MS: u64 = 30;
/// Ein Druck unter dieser Dauer ist kurz.
pub const SHORT_MAX_MS: u64 = 400;
/// Ab dieser Haltedauer gilt ein Druck als lang.
pub const LONG_MIN_MS: u64 = 600;
/// So lange nach dem Loslassen darf der zweite Druck eines Doppeldrucks beginnen.
pub const DOUBLE_WINDOW_MS: u64 = 350;

/// Ob zu dieser Taste eine Doppel-Geste gehört.
#[must_use]
pub const fn supports_double(button: Button) -> bool {
    matches!(button, Button::Up)
}

/// Ergebnis der Erkennung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEvent {
    /// Erkannte Geste.
    Gesture(Gesture),
    /// Eine lange gehaltene Taste wurde losgelassen.
    LongReleased(Button),
}

#[derive(Clone, Copy, Debug)]
struct Key {
    /// Letzter Rohwert und seit wann er anliegt.
    raw: bool,
    raw_since: u64,
    /// Entprellter Zustand: gedrückt.
    pressed: bool,
    pressed_at: u64,
    long_sent: bool,
    /// Loslasszeit eines ersten kurzen Drucks, der auf einen zweiten wartet.
    pending_short: Option<u64>,
    /// Die laufende Betätigung ist der zweite Druck.
    second: bool,
}

impl Key {
    const fn new() -> Self {
        Self {
            raw: false,
            raw_since: 0,
            pressed: false,
            pressed_at: 0,
            long_sent: false,
            pending_short: None,
            second: false,
        }
    }
}

const fn index(button: Button) -> usize {
    match button {
        Button::Up => 0,
        Button::Down => 1,
        Button::Rec => 2,
    }
}

const BUTTONS: [Button; 3] = [Button::Up, Button::Down, Button::Rec];

/// Gestenerkennung für HOCH, RUNTER und REC.
#[derive(Clone, Copy, Debug)]
pub struct Recognizer {
    keys: [Key; 3],
}

impl Default for Recognizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Recognizer {
    /// Neue Erkennung, alle Tasten losgelassen.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            keys: [Key::new(); 3],
        }
    }

    /// Nimmt die Rohpegel (`true` = gedrückt) in der Reihenfolge HOCH, RUNTER,
    /// REC. Je Aufruf höchstens zwei Ereignisse je Taste, über `emit` gemeldet.
    pub fn update(&mut self, raw: [bool; 3], now_ms: u64, emit: &mut impl FnMut(KeyEvent)) {
        for button in BUTTONS {
            let i = index(button);
            self.update_key(button, raw[i], now_ms, i, emit);
        }
    }

    fn update_key(
        &mut self,
        button: Button,
        raw: bool,
        now_ms: u64,
        i: usize,
        emit: &mut impl FnMut(KeyEvent),
    ) {
        let key = &mut self.keys[i];
        if raw != key.raw {
            key.raw = raw;
            key.raw_since = now_ms;
        }
        let gesture = |press| KeyEvent::Gesture(Gesture { button, press });

        // Flanke übernehmen, sobald der Pegel DEBOUNCE_MS stabil anliegt.
        if key.raw != key.pressed && now_ms.saturating_sub(key.raw_since) >= DEBOUNCE_MS {
            let edge_ms = key.raw_since;
            // Ein zu spät beobachtetes Fenster zuerst abschließen.
            if let Some(released_at) = key.pending_short
                && key.raw
                && edge_ms.saturating_sub(released_at) > DOUBLE_WINDOW_MS
            {
                key.pending_short = None;
                emit(gesture(Press::Short));
            }
            key.pressed = key.raw;
            if key.pressed {
                key.pressed_at = edge_ms;
                key.long_sent = false;
                key.second = key.pending_short.is_some();
            } else {
                let held = edge_ms.saturating_sub(key.pressed_at);
                if key.long_sent {
                    key.pending_short = None;
                    emit(KeyEvent::LongReleased(button));
                } else if held < SHORT_MAX_MS {
                    if key.second {
                        key.pending_short = None;
                        emit(gesture(Press::Double));
                    } else if supports_double(button) {
                        key.pending_short = Some(edge_ms);
                    } else {
                        emit(gesture(Press::Short));
                    }
                } else if key.second {
                    // Zweiter Druck zu lang für „doppelt“, aber auch nicht lang: der erste bleibt kurz.
                    key.pending_short = None;
                    emit(gesture(Press::Short));
                }
                key.second = false;
            }
        }

        if key.pressed && !key.long_sent && now_ms.saturating_sub(key.pressed_at) >= LONG_MIN_MS {
            if key.pending_short.take().is_some() {
                emit(gesture(Press::Short));
            }
            key.long_sent = true;
            emit(gesture(Press::Long));
        }

        if !key.pressed
            && let Some(released_at) = key.pending_short
            && now_ms.saturating_sub(released_at) >= DOUBLE_WINDOW_MS
        {
            key.pending_short = None;
            emit(gesture(Press::Short));
        }
    }
}

/// Rohpegel der drei logischen Tasten (HOCH, RUNTER, REC) aus den Pins
/// (`true` = gedrückt). Auf dem unmodifizierten Board sind nur BOOT und PWR
/// bestückt (Spezifikation 4): BOOT zählt als REC, und im Modus `taster` zählt
/// PWR als RUNTER (`pwr_is_down`). Im Modus `schieber` ist PWR der Schalter und
/// keine Taste.
#[must_use]
pub const fn logical_buttons(
    up: bool,
    down: bool,
    rec: bool,
    boot: bool,
    pwr: bool,
    pwr_is_down: bool,
) -> [bool; 3] {
    [up, down || (pwr_is_down && pwr), rec || boot]
}

/// Liest eine Konsolenzeile wie `hoch`, `runter`, `rec`, `rec lang` oder
/// `hoch doppelt` (Spezifikation 4, Punkt 3). Ohne Zusatz gilt „kurz“.
#[must_use]
pub fn parse_console(line: &str) -> Option<Gesture> {
    let mut words = line.split_ascii_whitespace();
    let name = words.next()?;
    let button = [
        ("hoch", Button::Up),
        ("runter", Button::Down),
        ("rec", Button::Rec),
    ]
    .into_iter()
    .find_map(|(word, button)| name.eq_ignore_ascii_case(word).then_some(button))?;
    let press = match words.next() {
        None => Press::Short,
        Some(word) if word.eq_ignore_ascii_case("kurz") => Press::Short,
        Some(word) if word.eq_ignore_ascii_case("lang") => Press::Long,
        Some(word) if word.eq_ignore_ascii_case("doppelt") => Press::Double,
        Some(_) => return None,
    };
    words.next().is_none().then_some(Gesture { button, press })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// Spielt (Zeit, HOCH, RUNTER, REC) ab und sammelt die Ereignisse mit Zeit.
    fn run(steps: &[(u64, [bool; 3])], until_ms: u64) -> Vec<(u64, KeyEvent)> {
        let mut recognizer = Recognizer::new();
        let mut out = Vec::new();
        let mut level = [false; 3];
        let mut next = 0;
        for now in 0..=until_ms {
            while next < steps.len() && steps[next].0 == now {
                level = steps[next].1;
                next += 1;
            }
            recognizer.update(level, now, &mut |event| out.push((now, event)));
        }
        out
    }

    const NONE: [bool; 3] = [false; 3];
    const UP: [bool; 3] = [true, false, false];
    const REC: [bool; 3] = [false, false, true];

    fn g(button: Button, press: Press) -> KeyEvent {
        KeyEvent::Gesture(Gesture { button, press })
    }

    #[test]
    fn short_rec_comes_on_release() {
        let events = run(&[(100, REC), (250, NONE)], 1000);
        assert_eq!(events, [(280, g(Button::Rec, Press::Short))]);
    }

    #[test]
    fn short_up_waits_for_double_window() {
        let events = run(&[(100, UP), (250, NONE)], 1000);
        // Loslassen bei 250, Fenster 350 ms.
        assert_eq!(events, [(600, g(Button::Up, Press::Short))]);
    }

    #[test]
    fn double_up() {
        let events = run(&[(100, UP), (200, NONE), (350, UP), (450, NONE)], 1500);
        assert_eq!(events, [(480, g(Button::Up, Press::Double))]);
    }

    #[test]
    fn two_slow_up_presses_are_two_shorts() {
        let events = run(&[(100, UP), (200, NONE), (700, UP), (800, NONE)], 1500);
        let kinds: Vec<_> = events.iter().map(|e| e.1).collect();
        assert_eq!(kinds, [g(Button::Up, Press::Short); 2]);
    }

    #[test]
    fn rec_has_no_double() {
        let events = run(&[(100, REC), (200, NONE), (350, REC), (450, NONE)], 1500);
        let kinds: Vec<_> = events.iter().map(|e| e.1).collect();
        assert_eq!(kinds, [g(Button::Rec, Press::Short); 2]);
    }

    #[test]
    fn long_fires_while_held_and_release_follows() {
        let events = run(&[(100, REC), (1500, NONE)], 2000);
        assert_eq!(
            events,
            [
                (700, g(Button::Rec, Press::Long)),
                (1530, KeyEvent::LongReleased(Button::Rec)),
            ]
        );
    }

    #[test]
    fn hold_between_short_and_long_is_ignored() {
        let events = run(&[(100, REC), (600, NONE)], 2000);
        assert_eq!(events, []);
    }

    #[test]
    fn bounce_is_filtered() {
        // 10 ms Störimpuls und Prellen beim Drücken und Loslassen.
        let events = run(
            &[
                (50, REC),
                (60, NONE),
                (100, REC),
                (105, NONE),
                (110, REC),
                (300, NONE),
                (310, REC),
                (315, NONE),
            ],
            1000,
        );
        assert_eq!(events, [(345, g(Button::Rec, Press::Short))]);
    }

    #[test]
    fn short_then_long_on_second_press_reports_both() {
        let events = run(&[(100, UP), (200, NONE), (300, UP), (1500, NONE)], 2000);
        let kinds: Vec<_> = events.iter().map(|e| e.1).collect();
        assert_eq!(
            kinds,
            [
                g(Button::Up, Press::Short),
                g(Button::Up, Press::Long),
                KeyEvent::LongReleased(Button::Up),
            ]
        );
    }

    #[test]
    fn second_press_in_dead_zone_gives_first_short() {
        let events = run(&[(100, UP), (200, NONE), (300, UP), (800, NONE)], 2000);
        let kinds: Vec<_> = events.iter().map(|e| e.1).collect();
        assert_eq!(kinds, [g(Button::Up, Press::Short)]);
    }

    #[test]
    fn buttons_are_independent() {
        let both = [true, false, true];
        let events = run(&[(100, both), (200, NONE)], 1000);
        let kinds: Vec<_> = events.iter().map(|e| e.1).collect();
        assert!(kinds.contains(&g(Button::Rec, Press::Short)));
        assert!(kinds.contains(&g(Button::Up, Press::Short)));
    }

    #[test]
    fn two_button_board_maps_boot_to_rec_and_pwr_to_down() {
        assert_eq!(
            logical_buttons(false, false, false, true, false, true),
            [false, false, true]
        );
        assert_eq!(
            logical_buttons(false, false, false, false, true, true),
            [false, true, false]
        );
        // Schieber: PWR ist keine Taste.
        assert_eq!(
            logical_buttons(false, false, false, false, true, false),
            [false; 3]
        );
        // Echte Taster haben Vorrang nicht, sie addieren sich.
        assert_eq!(
            logical_buttons(true, true, true, false, false, true),
            [true; 3]
        );
    }

    #[test]
    fn console_lines() {
        assert_eq!(parse_console("hoch"), Some(Gesture::short(Button::Up)));
        assert_eq!(
            parse_console("  RUNTER  "),
            Some(Gesture::short(Button::Down))
        );
        assert_eq!(parse_console("rec lang"), Some(Gesture::long(Button::Rec)));
        assert_eq!(
            parse_console("hoch doppelt"),
            Some(Gesture::double(Button::Up))
        );
        assert_eq!(parse_console("rec kurz"), Some(Gesture::short(Button::Rec)));
        assert_eq!(parse_console("rec lang extra"), None);
        assert_eq!(parse_console("rec schnell"), None);
        assert_eq!(parse_console("links"), None);
        assert_eq!(parse_console(""), None);
    }
}
