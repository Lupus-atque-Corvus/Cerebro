//! Gerätelogik von Cerebro ohne Hardwarezugriff.
//!
//! Das Crate läuft auf dem Gerät (`no_std`) und im Test auf dem PC
//! (`cargo test`). Enthalten: Umrechnung der Akkuspannung, Beobachtung von
//! Eingangspegeln (F0) und die grafische Oberfläche für das E-Paper
//! ([`ui`], Auftrag Display Teil 2). Ab F1 kommt die Gestenerkennung dazu
//! (Spezifikation 5.1).

#![cfg_attr(not(test), no_std)]

pub mod battery;
pub mod dock;
pub mod einrichtung;
pub mod feedback;
pub mod haptics;
pub mod ki;
pub mod levels;
pub mod manifest;
pub mod power;
pub mod recording;
pub mod rtc;
pub mod shtc3;
pub mod ui;
pub mod web;
pub mod wlan;
