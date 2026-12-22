//! WLAN: Funkstille während einer Aufnahme (Spezifikation 11). Ohne Hardwarezugriff, den
//! Funk bedient die Firmware.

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
}
