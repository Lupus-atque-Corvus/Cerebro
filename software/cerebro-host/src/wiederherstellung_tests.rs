//! Prüft die Wiederherstellung abgebrochener Aufnahmen aus der Firmware (`wiederherstellung.rs`).

#![allow(missing_docs, clippy::unwrap_used)]

#[path = "../../firmware/src/wiederherstellung.rs"]
mod wiederherstellung;

use std::fs::{self, File};
use std::io::Write as _;
use std::path::PathBuf;

use cerebro_core::recording::{Kind, Metadata, SyncState, recording_start, wav_header};
use serde_json::Value;

use super::check_wav;

const ID: &str = "20261211-193012-a1b2";
/// 2 s Ton.
const AUDIO: usize = 64_000;

struct Card(PathBuf);

impl Drop for Card {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Card {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("cerebro-karte-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("aufnahmen/2026-12-11")).unwrap();
        Self(root)
    }

    fn path(&self, ext: &str) -> PathBuf {
        self.0.join(format!("aufnahmen/2026-12-11/{ID}.{ext}"))
    }

    /// WAV wie nach einem Stromausfall: Kopf mit Länge 0, dahinter `audio` Byte Ton.
    fn broken_wav(&self, audio: usize) {
        let mut data = wav_header(0).to_vec();
        data.resize(data.len() + audio, 7);
        fs::write(self.path("wav"), data).unwrap();
    }

    fn meta(&self, plugin: &str, duration_ms: u32, sync: SyncState) {
        let start = recording_start(ID).unwrap();
        let meta = Metadata {
            id: ID,
            start: &start,
            clock_ok: true,
            kind: Kind::Note,
            plugin,
            sync,
            duration_ms,
            markers: &[],
            pauses: &[],
        };
        wiederherstellung::write_metadata(&self.path("json"), &meta).unwrap();
    }

    fn run(&self) -> usize {
        let (repaired, errors) = wiederherstellung::run(&self.0);
        assert!(errors.is_empty(), "{errors:?}");
        repaired
    }

    fn json(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(self.path("json")).unwrap()).unwrap()
    }

    /// Die Aufnahme ist vollständig und wartet auf den Upload.
    fn assert_repaired(&self, plugin: &str) {
        check_wav(&fs::read(self.path("wav")).unwrap()).unwrap();
        let json = self.json();
        assert_eq!(json["id"], ID);
        assert_eq!(json["start"], "2026-12-11T19:30:12+01:00");
        assert_eq!(json["dauer_ms"], 2_000);
        assert_eq!(json["plugin"], plugin);
        assert_eq!(json["sync"], "wartet");
        // Der Upload sucht genau diesen Text, nicht nur den Wert.
        let text = fs::read_to_string(self.path("json")).unwrap();
        assert!(text.contains("\"sync\": \"wartet\""));
    }
}

#[test]
fn audio_without_metadata_becomes_a_waiting_recording() {
    let card = Card::new("ohne-json");
    card.broken_wav(AUDIO);
    assert_eq!(card.run(), 1);
    card.assert_repaired("auto");
    assert_eq!(card.run(), 0, "zweiter Lauf ändert nichts");
}

#[test]
fn unfinished_metadata_keeps_its_plugin() {
    let card = Card::new("plugin");
    card.broken_wav(AUDIO);
    card.meta("einkauf", 0, SyncState::Pending);
    assert_eq!(card.run(), 1);
    card.assert_repaired("einkauf");
}

#[test]
fn empty_or_broken_metadata_is_rebuilt() {
    for text in ["", "{\n  \"id\": \"2026", "\0\0\0\0"] {
        let card = Card::new("kaputt");
        card.broken_wav(AUDIO);
        fs::write(card.path("json"), text).unwrap();
        assert_eq!(card.run(), 1, "{text:?}");
        card.assert_repaired("auto");
    }
}

#[test]
fn interrupted_replace_keeps_the_new_metadata() {
    let card = Card::new("ersetzen");
    card.broken_wav(AUDIO);
    card.meta("einkauf", 2_000, SyncState::Confirmed);
    fs::rename(card.path("json"), card.path("json.tmp")).unwrap();
    assert_eq!(card.run(), 0);
    assert_eq!(card.json()["plugin"], "einkauf");
    assert_eq!(card.json()["sync"], "bestaetigt");
}

#[test]
fn metadata_without_audio_does_not_wait_forever() {
    for audio in [None, Some(0), Some(44)] {
        let card = Card::new("leer");
        if let Some(len) = audio {
            fs::write(card.path("wav"), &wav_header(0)[..len]).unwrap();
        }
        card.meta("auto", 0, SyncState::Pending);
        assert_eq!(card.run(), 0);
        assert!(!card.path("json").exists(), "{audio:?}");
        assert_eq!(
            fs::metadata(card.path("wav")).ok().map(|m| m.len()),
            audio.map(|l| l as u64)
        );
        assert_eq!(card.run(), 0);
        assert!(!card.path("json").exists(), "ohne Ton entsteht nichts");
    }
}

#[test]
fn finished_recordings_stay_untouched() {
    for sync in [SyncState::Pending, SyncState::Confirmed] {
        let card = Card::new("fertig");
        card.broken_wav(AUDIO);
        card.meta("auto", 2_500, sync);
        fs::write(card.path("einordnung.json"), "{}").unwrap();
        let before = [
            fs::read(card.path("wav")).unwrap(),
            fs::read(card.path("json")).unwrap(),
        ];
        assert_eq!(card.run(), 0);
        let after = [
            fs::read(card.path("wav")).unwrap(),
            fs::read(card.path("json")).unwrap(),
        ];
        assert_eq!(before, after);
        // Ton gelöscht, Metadaten fertig: bleibt ebenfalls.
        fs::remove_file(card.path("wav")).unwrap();
        assert_eq!(card.run(), 0);
        assert!(card.path("json").exists());
    }
}

#[test]
fn header_follows_the_file_length() {
    let card = Card::new("kopf");
    let mut wav = File::create(card.path("wav")).unwrap();
    wav.write_all(&wav_header(0)).unwrap();
    assert_eq!(wiederherstellung::write_header(&mut wav).unwrap(), 0);
    wav.write_all(&[7; 640]).unwrap();
    assert_eq!(wiederherstellung::write_header(&mut wav).unwrap(), 640);
    wav.write_all(&[7; 640]).unwrap();
    assert_eq!(wiederherstellung::write_header(&mut wav).unwrap(), 1_280);
    check_wav(&fs::read(card.path("wav")).unwrap()).unwrap();
}
