//! Anzeige-Trait und Refresh-Planer.
//!
//! Der Trait beschreibt ein Panel mit seinen Fähigkeiten. Die Treiber für das
//! Schwarz/Weiß-Panel (GDEY029T94, SSD1680) und das alte Farbpanel (SSD2681)
//! implementieren ihn; die Oberfläche bleibt gleich.
//!
//! Der [`RefreshPlanner`] entscheidet, ob und wie ein neuer Puffer gezeigt
//! wird (Auftrag Display, Entscheidungen von Traum vom 11.12.2026):
//! - Aktive Bedienung (Menü offen, Bildschirmwechsel per Taste): Refreshs
//!   dürfen direkt aufeinander folgen, jeweils nach dem vorigen (BUSY frei,
//!   Panel im Sleep; das stellt der Treiber sicher).
//! - Ruhezustand: höchstens ein Refresh je [`IDLE_MIN_INTERVAL_MS`], mindestens
//!   einer je [`MAX_INTERVAL_MS`].
//! - Jeder Refresh zählt; die Firmware speichert den Zähler in NVS.

use super::framebuffer::{Area, Framebuffer};

/// Mindestabstand zweier Refreshs im Ruhezustand (180 s, Waveshare).
pub const IDLE_MIN_INTERVAL_MS: u64 = 180_000;
/// Spätestens nach dieser Zeit wird aufgefrischt, auch ohne Änderung (24 h).
pub const MAX_INTERVAL_MS: u64 = 24 * 60 * 60 * 1000;
/// Nach so vielen Teil-Refreshs in Folge kommt ein Voll-Refresh gegen
/// Geisterbilder. Gilt nur für Panels mit Teil-Refresh.
pub const PARTIAL_BEFORE_FULL: u32 = 5;

/// Fähigkeiten eines Panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    /// Erwartete Dauer eines Voll-Refreshs in ms.
    pub refresh_ms: u32,
    /// Erwartete Dauer eines Teil-Refreshs in ms, `None` ohne Teil-Refresh.
    pub partial_refresh_ms: Option<u32>,
}

/// Ein Panel, das einen [`Framebuffer`] zeigen kann.
pub trait Display {
    /// Fehler des Treibers.
    type Error;

    /// Fähigkeiten des Panels.
    fn capabilities(&self) -> Capabilities;

    /// Zeigt `frame`. Mit `Some(area)` nur diesen Bereich (Teil-Refresh), mit
    /// `None` alles. Kehrt erst zurück, wenn das Panel fertig ist und schläft.
    ///
    /// # Errors
    ///
    /// Fehler des Treibers, zum Beispiel BUSY-Zeitüberschreitung.
    fn show(&mut self, frame: &Framebuffer, area: Option<Area>) -> Result<(), Self::Error>;
}

/// Was als Nächstes zu tun ist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Nichts zeigen.
    Wait,
    /// Voll-Refresh.
    Full,
    /// Teil-Refresh dieses Bereichs.
    Partial(Area),
}

/// Merkt sich das gezeigte Bild und entscheidet über den nächsten Refresh.
#[derive(Clone, Debug)]
pub struct RefreshPlanner {
    shown: Option<Framebuffer>,
    last_refresh_ms: u64,
    partial_in_a_row: u32,
    count: u32,
}

impl RefreshPlanner {
    /// Neuer Planer. `count` ist der in NVS gespeicherte Zählerstand.
    #[must_use]
    pub const fn new(count: u32) -> Self {
        Self {
            shown: None,
            last_refresh_ms: 0,
            partial_in_a_row: 0,
            count,
        }
    }

    /// Bisherige Refreshs insgesamt (für NVS).
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// Ob das Panel gerade genau `frame` zeigt.
    #[must_use]
    pub fn shows(&self, frame: &Framebuffer) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.changed_area(frame).is_none())
    }

    /// Nach einem gescheiterten Refresh: Was auf dem Panel steht, ist unbekannt, das nächste
    /// Bild kommt mit einem Voll-Refresh.
    pub fn forget(&mut self) {
        self.shown = None;
    }

    /// Entscheidet, ob `next` jetzt gezeigt werden soll.
    ///
    /// `active`: Das Gerät wird gerade bedient (`Ui::is_active`).
    #[must_use]
    pub fn plan(&self, next: &Framebuffer, now_ms: u64, active: bool, caps: Capabilities) -> Plan {
        let Some(shown) = &self.shown else {
            return Plan::Full;
        };
        let since = now_ms.saturating_sub(self.last_refresh_ms);
        let Some(area) = shown.changed_area(next) else {
            // Unverändert: nur das tägliche Auffrischen.
            return if since >= MAX_INTERVAL_MS {
                Plan::Full
            } else {
                Plan::Wait
            };
        };
        if !active && since < IDLE_MIN_INTERVAL_MS {
            return Plan::Wait;
        }
        let rotation_changed = shown.rotate_180() != next.rotate_180();
        if caps.partial_refresh_ms.is_some()
            && !rotation_changed
            && self.partial_in_a_row < PARTIAL_BEFORE_FULL
            && area != Area::FULL
        {
            Plan::Partial(area)
        } else {
            Plan::Full
        }
    }

    /// Nach erfolgreichem Refresh aufrufen.
    pub fn mark_shown(&mut self, frame: &Framebuffer, plan: Plan, now_ms: u64) {
        self.shown = Some(frame.clone());
        self.last_refresh_ms = now_ms;
        self.count = self.count.saturating_add(1);
        self.partial_in_a_row = match plan {
            Plan::Partial(_) => self.partial_in_a_row + 1,
            Plan::Full | Plan::Wait => 0,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_graphics::pixelcolor::BinaryColor;
    use embedded_graphics::prelude::*;

    const G_PANEL: Capabilities = Capabilities {
        refresh_ms: 20_000,
        partial_refresh_ms: None,
    };
    const BW_PANEL: Capabilities = Capabilities {
        refresh_ms: 2_000,
        partial_refresh_ms: Some(300),
    };

    fn frame_with_dot(x: i32) -> Framebuffer {
        let mut fb = Framebuffer::new(false);
        Pixel(Point::new(x, 10), BinaryColor::On)
            .draw(&mut fb)
            .unwrap();
        fb
    }

    #[test]
    fn first_frame_is_full() {
        let p = RefreshPlanner::new(0);
        assert_eq!(
            p.plan(&Framebuffer::new(false), 0, false, G_PANEL),
            Plan::Full
        );
    }

    #[test]
    fn idle_waits_180_s_active_does_not() {
        let mut p = RefreshPlanner::new(41);
        let a = frame_with_dot(1);
        p.mark_shown(&a, Plan::Full, 1_000);
        assert_eq!(p.count(), 42);
        let b = frame_with_dot(50);
        assert_eq!(
            p.plan(&b, 1_000 + IDLE_MIN_INTERVAL_MS - 1, false, G_PANEL),
            Plan::Wait
        );
        assert_eq!(
            p.plan(&b, 1_000 + IDLE_MIN_INTERVAL_MS, false, G_PANEL),
            Plan::Full
        );
        assert_eq!(p.plan(&b, 1_001, true, G_PANEL), Plan::Full);
    }

    #[test]
    fn unchanged_frame_refreshes_once_a_day() {
        let mut p = RefreshPlanner::new(0);
        let a = frame_with_dot(1);
        p.mark_shown(&a, Plan::Full, 0);
        assert_eq!(p.plan(&a, MAX_INTERVAL_MS - 1, true, G_PANEL), Plan::Wait);
        assert_eq!(p.plan(&a, MAX_INTERVAL_MS, false, G_PANEL), Plan::Full);
    }

    #[test]
    fn failed_refresh_forces_a_full_one() {
        let mut p = RefreshPlanner::new(0);
        let a = frame_with_dot(1);
        p.mark_shown(&a, Plan::Full, 0);
        assert!(p.shows(&a));
        assert!(!p.shows(&frame_with_dot(50)));
        p.forget();
        assert!(!p.shows(&a));
        // Auch dasselbe Bild muss noch einmal aufs Panel.
        assert_eq!(p.plan(&a, 1, false, BW_PANEL), Plan::Full);
    }

    #[test]
    fn partial_panel_gets_partial_then_full() {
        let mut p = RefreshPlanner::new(0);
        p.mark_shown(&frame_with_dot(1), Plan::Full, 0);
        for i in 0..PARTIAL_BEFORE_FULL {
            let next = frame_with_dot(20 + i as i32 * 8);
            let plan = p.plan(&next, 1 + u64::from(i), true, BW_PANEL);
            assert!(matches!(plan, Plan::Partial(_)), "{i}: {plan:?}");
            p.mark_shown(&next, plan, 1 + u64::from(i));
        }
        let plan = p.plan(&frame_with_dot(100), 100, true, BW_PANEL);
        assert_eq!(plan, Plan::Full);
    }

    #[test]
    fn g_panel_never_gets_partial() {
        let mut p = RefreshPlanner::new(0);
        p.mark_shown(&frame_with_dot(1), Plan::Full, 0);
        assert_eq!(p.plan(&frame_with_dot(9), 5, true, G_PANEL), Plan::Full);
    }

    #[test]
    fn rotation_change_forces_full() {
        let mut p = RefreshPlanner::new(0);
        p.mark_shown(&frame_with_dot(1), Plan::Full, 0);
        let mut rotated = Framebuffer::new(true);
        Pixel(Point::new(0, 0), BinaryColor::On)
            .draw(&mut rotated)
            .unwrap();
        assert_eq!(p.plan(&rotated, 5, true, BW_PANEL), Plan::Full);
    }
}
