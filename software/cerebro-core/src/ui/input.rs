//! Tastengesten als Eingang der Oberfläche.
//!
//! Die Gestenerkennung selbst (Entprellung, kurz, lang, doppelt) steht in `gestures`;
//! die Oberfläche bekommt nur das Ergebnis. BOOT zählt als REC
//! (Spezifikation 4, Punkt 2).

/// Taste am Gerät.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// HOCH (GPIO1).
    Up,
    /// RUNTER (GPIO2).
    Down,
    /// REC (GPIO3) oder BOOT (GPIO0).
    Rec,
}

/// Art des Drückens laut Spezifikation 3.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Kurz, unter 400 ms.
    Short,
    /// Lang, ab 600 ms gehalten.
    Long,
    /// Zwei kurze Drücke innerhalb von 350 ms.
    Double,
}

/// Erkannte Geste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gesture {
    /// Welche Taste.
    pub button: Button,
    /// Wie gedrückt.
    pub press: Press,
}

impl Gesture {
    /// Kurzer Druck auf `button`.
    #[must_use]
    pub const fn short(button: Button) -> Self {
        Self {
            button,
            press: Press::Short,
        }
    }

    /// Langer Druck auf `button`.
    #[must_use]
    pub const fn long(button: Button) -> Self {
        Self {
            button,
            press: Press::Long,
        }
    }

    /// Doppelter Druck auf `button`.
    #[must_use]
    pub const fn double(button: Button) -> Self {
        Self {
            button,
            press: Press::Double,
        }
    }
}
