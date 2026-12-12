//! Pegel digitaler Eingänge beobachten und Änderungen mit Zeitstempel melden.
//!
//! F0 schreibt damit die Pegel von BOOT, HOCH, RUNTER, REC und PWR ins Log.
//! Ab F1 liefert dieselbe Stufe die Rohereignisse für die Gestenerkennung;
//! die Entprellung kommt dort dazu.

use core::fmt;

/// Logischer Pegel eines digitalen Eingangs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// Logisch 0.
    Low,
    /// Logisch 1.
    High,
}

impl Level {
    /// Pegel aus dem Ergebnis einer `is_high()`-Abfrage.
    #[must_use]
    pub const fn from_is_high(is_high: bool) -> Self {
        if is_high { Self::High } else { Self::Low }
    }

    /// Kurzname für das Log.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::High => "HIGH",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Eine erkannte Pegeländerung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelChange {
    /// Pegel vor der Änderung.
    pub from: Level,
    /// Pegel nach der Änderung.
    pub to: Level,
    /// Zeitpunkt der Änderung in ms seit dem Start.
    pub at_ms: u64,
    /// Wie lange der vorherige Pegel anlag, in ms.
    pub held_ms: u64,
}

/// Beobachtet einen Eingang: letzter Pegel, seit wann er anliegt und wie oft
/// er gewechselt hat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelWatch {
    level: Level,
    since_ms: u64,
    changes: u32,
}

impl LevelWatch {
    /// Startet die Beobachtung mit dem ersten Messwert.
    #[must_use]
    pub const fn new(level: Level, now_ms: u64) -> Self {
        Self {
            level,
            since_ms: now_ms,
            changes: 0,
        }
    }

    /// Übernimmt einen neuen Messwert und meldet eine Änderung.
    ///
    /// Läuft die Zeit rückwärts, zählt die Haltedauer als 0 ms.
    pub fn update(&mut self, level: Level, now_ms: u64) -> Option<LevelChange> {
        if level == self.level {
            return None;
        }
        let change = LevelChange {
            from: self.level,
            to: level,
            at_ms: now_ms,
            held_ms: now_ms.saturating_sub(self.since_ms),
        };
        self.level = level;
        self.since_ms = now_ms;
        self.changes = self.changes.saturating_add(1);
        Some(change)
    }

    /// Aktueller Pegel.
    #[must_use]
    pub const fn level(&self) -> Level {
        self.level
    }

    /// Zeitpunkt der letzten Änderung, vor der ersten Änderung der Startzeitpunkt (ms).
    #[must_use]
    pub const fn since_ms(&self) -> u64 {
        self.since_ms
    }

    /// Anzahl der Änderungen seit dem Start.
    #[must_use]
    pub const fn changes(&self) -> u32 {
        self.changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_from_is_high() {
        assert_eq!(Level::from_is_high(true), Level::High);
        assert_eq!(Level::from_is_high(false), Level::Low);
    }

    #[test]
    fn level_text_for_the_log() {
        assert_eq!(Level::High.to_string(), "HIGH");
        assert_eq!(Level::Low.to_string(), "LOW");
    }

    #[test]
    fn same_level_reports_nothing() {
        let mut watch = LevelWatch::new(Level::High, 100);
        assert_eq!(watch.update(Level::High, 200), None);
        assert_eq!(watch.level(), Level::High);
        assert_eq!(watch.since_ms(), 100);
        assert_eq!(watch.changes(), 0);
    }

    #[test]
    fn change_reports_previous_level_and_hold_time() {
        let mut watch = LevelWatch::new(Level::High, 100);
        let change = watch.update(Level::Low, 1_350);
        assert_eq!(
            change,
            Some(LevelChange {
                from: Level::High,
                to: Level::Low,
                at_ms: 1_350,
                held_ms: 1_250,
            })
        );
        assert_eq!(watch.level(), Level::Low);
        assert_eq!(watch.since_ms(), 1_350);
        assert_eq!(watch.changes(), 1);
    }

    #[test]
    fn press_and_release_measures_press_duration() {
        let mut watch = LevelWatch::new(Level::High, 0);
        watch.update(Level::Low, 5_000);
        let release = watch
            .update(Level::High, 5_420)
            .expect("Loslassen erwartet");
        assert_eq!(release.from, Level::Low);
        assert_eq!(release.held_ms, 420);
        assert_eq!(watch.changes(), 2);
    }

    #[test]
    fn time_running_backwards_gives_zero_hold_time() {
        let mut watch = LevelWatch::new(Level::Low, 1_000);
        let change = watch.update(Level::High, 900).expect("Änderung erwartet");
        assert_eq!(change.held_ms, 0);
    }

    #[test]
    fn change_counter_saturates() {
        let mut watch = LevelWatch {
            level: Level::High,
            since_ms: 0,
            changes: u32::MAX,
        };
        watch.update(Level::Low, 1);
        assert_eq!(watch.changes(), u32::MAX);
    }
}
