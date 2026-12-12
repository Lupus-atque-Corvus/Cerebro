//! Gerätelogik von Cerebro ohne Hardwarezugriff.
//!
//! Das Crate läuft auf dem Gerät (`no_std`) und im Test auf dem PC
//! (`cargo test`). Stand F0: Umrechnung der Akkuspannung und Beobachtung von
//! Eingangspegeln. Ab F1 kommen Gestenerkennung, Zustandsautomat und
//! Menümodell dazu (Spezifikation 5.1).

#![cfg_attr(not(test), no_std)]

pub mod battery;
pub mod levels;
