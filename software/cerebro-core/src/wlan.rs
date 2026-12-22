//! WLAN: Reihenfolge der gespeicherten Netze und Funkstille während einer Aufnahme
//! (Spezifikation 11). Ohne Hardwarezugriff, den Funk bedient die Firmware.

use core::cmp::Reverse;
use core::sync::atomic::{AtomicBool, Ordering};

/// Schaltet den Funk mit `start` ein, aber nicht während einer Aufnahme; `true`, wenn er danach
/// an sein darf.
///
/// Beginnt die Aufnahme, während `start` läuft, hat die Hauptschleife einen Funk abgeschaltet,
/// der noch gar nicht an war. Deshalb die zweite Prüfung danach, sie ruft `stop`.
///
/// # Errors
///
/// Der Fehler von `start`.
pub fn start_unless_recording<R, E>(
    radio: &mut R,
    recording: &AtomicBool,
    start: impl FnOnce(&mut R) -> Result<(), E>,
    stop: impl FnOnce(&mut R),
) -> Result<bool, E> {
    if recording.load(Ordering::SeqCst) {
        return Ok(false);
    }
    let result = start(radio);
    if recording.load(Ordering::SeqCst) {
        stop(radio);
        return Ok(false);
    }
    result.map(|()| true)
}

/// Gespeichertes Netz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Network<'a> {
    /// Platz im Speicher (1 bis 5).
    pub slot: u8,
    /// Name.
    pub ssid: &'a str,
    /// Signalstärke in dBm, `None`: im Suchlauf nicht gefunden.
    pub signal: Option<i8>,
}

impl Network<'_> {
    /// Zahl der Versuche nach dem Suchlauf. `last` ist der Platz des zuletzt genutzten Netzes,
    /// das vor dem Suchlauf schon gescheitert ist.
    #[must_use]
    pub fn tries(&self, last: Option<u8>) -> u8 {
        match self.signal {
            // Handy-Hotspots antworten dem ersten Versuch oft nicht, siehe `netz.rs`.
            Some(_) => 2,
            None if last == Some(self.slot) => 0,
            None => 1,
        }
    }
}

/// Trägt das Ergebnis des Suchlaufs ein und ordnet: gefundene Netze nach Signalstärke, danach
/// die nicht gefundenen (etwa mit verstecktem Namen), bei Gleichstand nach Platz.
pub fn rank(networks: &mut [Network<'_>], found: &[(&str, i8)]) {
    for network in &mut *networks {
        network.signal = found
            .iter()
            .filter(|(ssid, _)| *ssid == network.ssid)
            .map(|&(_, signal)| signal)
            .max();
    }
    networks.sort_unstable_by_key(|n| (Reverse(n.signal), n.slot));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// Protokoll statt Funk.
    type Log = Vec<&'static str>;

    fn start(recording: &AtomicBool, begins_during_start: bool) -> (bool, Log) {
        let mut log = Log::new();
        let on = start_unless_recording(
            &mut log,
            recording,
            |log| {
                log.push("start");
                recording.fetch_or(begins_during_start, Ordering::SeqCst);
                Ok::<(), ()>(())
            },
            |log| log.push("stop"),
        );
        (on.unwrap(), log)
    }

    #[test]
    fn radio_starts_without_recording() {
        assert_eq!(start(&AtomicBool::new(false), false).1, ["start"]);
    }

    #[test]
    fn radio_stays_off_during_a_recording() {
        assert_eq!(start(&AtomicBool::new(true), false), (false, Log::new()));
    }

    #[test]
    fn radio_goes_off_again_when_a_recording_begins_during_the_start() {
        let recording = AtomicBool::new(false);
        assert_eq!(
            start(&recording, true),
            (false, Log::from(["start", "stop"]))
        );
    }

    fn slots(
        saved: &[(u8, &'static str)],
        found: &[(&str, i8)],
        last: Option<u8>,
    ) -> Vec<(u8, u8)> {
        let mut networks: Vec<_> = saved
            .iter()
            .map(|&(slot, ssid)| Network {
                slot,
                ssid,
                signal: None,
            })
            .collect();
        rank(&mut networks, found);
        networks.iter().map(|n| (n.slot, n.tries(last))).collect()
    }

    #[test]
    fn found_networks_come_first_by_signal() {
        let saved = [(1, "Büro"), (2, "Handy"), (3, "Zuhause"), (5, "Garten")];
        let found = [("Fremd", -30), ("Handy", -70), ("Zuhause", -50)];
        assert_eq!(
            slots(&saved, &found, None),
            [(3, 2), (2, 2), (1, 1), (5, 1)]
        );
        assert_eq!(slots(&saved, &[], None), [(1, 1), (2, 1), (3, 1), (5, 1)]);
        assert_eq!(slots(&[], &found, None), []);
    }

    #[test]
    fn strongest_access_point_of_a_name_counts() {
        let saved = [(1, "Handy"), (2, "Haus"), (4, "Haus")];
        let found = [("Haus", -80), ("Handy", -60), ("Haus", -40)];
        assert_eq!(slots(&saved, &found, None), [(2, 2), (4, 2), (1, 2)]);
    }

    #[test]
    fn last_network_is_tried_again_only_when_found() {
        let saved = [(1, "Büro"), (2, "Handy")];
        assert_eq!(slots(&saved, &[], Some(2)), [(1, 1), (2, 0)]);
        assert_eq!(slots(&saved, &[("Handy", -60)], Some(2)), [(2, 2), (1, 1)]);
        // Der zuletzt genutzte Platz ist inzwischen gelöscht.
        assert_eq!(slots(&saved, &[], Some(4)), [(1, 1), (2, 1)]);
    }
}
