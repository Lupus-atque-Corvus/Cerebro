//! Grafische Oberfläche für das E-Paper (Auftrag Display, Teil 2).
//!
//! Aufbau:
//! - [`input`]: Tastengesten als Eingang.
//! - [`gestures`]: Gestenerkennung aus Tastenpegeln und virtuelle Tasten der Konsole.
//! - [`data`]: Daten, die die Firmware für die Anzeige bereitstellt.
//! - [`state`]: Zustandsautomat. Zustand plus Ereignis ergibt neuen Zustand,
//!   eine Rückmeldung (Klick) und höchstens eine Aktion für die Firmware.
//! - [`framebuffer`]: 1 Bit je Pixel, 128 × 296 hochkant, Drehung um 180° als Einstellung.
//! - [`render`]: zeichnet einen Bildschirm auf ein beliebiges `DrawTarget`
//!   mit `BinaryColor`.
//! - [`fonts`], [`strings`]: Bitmap-Schriften und feste Texte der Oberfläche.
//! - [`display`]: Anzeige-Trait mit Fähigkeiten und der Planer, der entscheidet,
//!   wann ein Refresh erlaubt ist.
//!
//! Kein Hardwarezugriff, kein `alloc`. Die Firmware rendert nach jedem
//! Ereignis den aktuellen Zustand in einen Puffer. Der Anzeige-Task schickt
//! immer nur den neuesten Puffer, sobald der Planer es erlaubt; Zwischenstände
//! fallen dadurch weg.

pub mod data;
pub mod display;
pub mod fonts;
pub mod framebuffer;
pub mod gestures;
pub mod input;
pub mod render;
pub mod state;
pub mod strings;
pub mod text;
