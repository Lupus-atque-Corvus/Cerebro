//! Aufnahmeformat (Spezifikation 6, Vorbereitung F3): WAV-Kopf, Namen auf der
//! microSD, Metadaten-JSON und der Verlauf einer Aufnahme mit Markern und Pausen.
//!
//! Kein Hardwarezugriff und kein `alloc`; die Firmware schreibt die Dateien.
//!
//! Auslegung der Zeiten (Spezifikation 6, Vorschlag): Alle Zeiten in den
//! Metadaten zählen in Millisekunden ab Aufnahmebeginn auf der Wanduhr, Pausen
//! eingerechnet. `dauer_ms` ist die Gesamtdauer. Das WAV enthält nur Ton ohne
//! die Pausen, seine Länge ist `dauer_ms` minus die Summe der Pausen
//! ([`Session::audio_ms`]).

use core::fmt::{self, Write};

use crate::rtc::{DateTime, berlin_offset_min, is_calendar_day};
use crate::ui::data::{Date, Time};
use crate::ui::text::TextBuf;
use crate::web::valid_id;

/// Abtastrate in Hz.
pub const SAMPLE_RATE: u32 = 16_000;
/// Bytes je Abtastwert (16 Bit mono).
pub const BYTES_PER_SAMPLE: u32 = 2;
/// Länge des WAV-Kopfes.
pub const WAV_HEADER_LEN: usize = 44;
/// Mehr Marker je Aufnahme werden nicht gespeichert.
pub const MAX_MARKERS: usize = 256;
/// Mehr Pausen je Aufnahme werden nicht gespeichert.
pub const MAX_PAUSES: usize = 64;

/// Freier Platz in Byte, ab dem eine Aufnahme beginnen darf (rund 4 min Ton).
///
/// Diese und die beiden folgenden Schwellen sind Vorschläge ohne Messung am Board.
pub const START_MIN_FREE: u64 = 8 * 1024 * 1024;
/// Unter diesem freien Platz endet eine laufende Aufnahme ordentlich, solange Kopf,
/// Metadaten und der Ton im Puffer (256 KB) noch sicher auf die Karte passen.
pub const STOP_MIN_FREE: u64 = 4 * 1024 * 1024;
/// So viel Platz braucht es für Transkript und Einordnung, bevor ein bezahlter Aufruf beginnt.
pub const RESULT_MIN_FREE: u64 = 1024 * 1024;

/// Ob der freie Platz reicht. Ist er nicht lesbar (`None`), gilt er als ausreichend: Eine
/// Aufnahme zu verweigern wäre der größere Schaden, der Schreibfehler fällt später auf.
#[must_use]
pub const fn has_room(free: Option<u64>, min: u64) -> bool {
    match free {
        Some(free) => free >= min,
        None => true,
    }
}

/// Kopf einer WAV-Datei (PCM, 16 kHz, 16 Bit, mono) für `data_len` Byte Ton.
///
/// Die Firmware schreibt ihn zuerst mit 0 und danach, am Ende der Aufnahme,
/// mit der echten Länge noch einmal an den Dateianfang.
#[must_use]
pub fn wav_header(data_len: u32) -> [u8; WAV_HEADER_LEN] {
    let byte_rate = SAMPLE_RATE * BYTES_PER_SAMPLE;
    let mut h = [0u8; WAV_HEADER_LEN];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&data_len.saturating_add(36).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    h[22..24].copy_from_slice(&1u16.to_le_bytes()); // mono
    h[24..28].copy_from_slice(&SAMPLE_RATE.to_le_bytes());
    h[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    h[32..34].copy_from_slice(&(BYTES_PER_SAMPLE as u16).to_le_bytes()); // Blockgröße
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    h
}

/// Art der Aufnahme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Notiz.
    Note,
    /// Frage an das Gerät.
    Question,
}

impl Kind {
    /// Wert im JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Note => "notiz",
            Self::Question => "frage",
        }
    }
}

/// Woher der Ton kommt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Mikrofon über den Codec.
    Microphone,
    /// Zähler statt Ton, nur für Prüfungen (`test quelle zaehler`).
    Counter,
}

/// Quelle der nächsten Aufnahme. Ohne Codec gibt es keine (`None`): Der Zähler darf nie als
/// echte Aufnahme durchgehen, nur wer ihn ausdrücklich gewählt hat, bekommt ihn.
#[must_use]
pub const fn choose_source(codec: bool, counter: bool) -> Option<Source> {
    if counter {
        Some(Source::Counter)
    } else if codec {
        Some(Source::Microphone)
    } else {
        None
    }
}

/// Stand der Übertragung zum Host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncState {
    /// Noch nicht gesendet.
    Pending,
    /// Gesendet, Bestätigung fehlt.
    Sent,
    /// Der Host hat bestätigt; erst jetzt darf gelöscht werden.
    Confirmed,
}

impl SyncState {
    /// Wert im JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "wartet",
            Self::Sent => "gesendet",
            Self::Confirmed => "bestaetigt",
        }
    }
}

/// Kennung wie `20261211-193012-a1b2`: Ortszeit des Starts und vier Hexziffern
/// (`suffix`, etwa aus dem Zufallsgenerator), damit zwei Aufnahmen in
/// derselben Sekunde verschiedene Namen haben.
#[must_use]
pub fn recording_id(start: &DateTime, suffix: u16) -> TextBuf<24> {
    let mut id = TextBuf::new();
    let _ = write!(
        id,
        "{:04}{:02}{:02}-{:02}{:02}{:02}-{suffix:04x}",
        start.date.year,
        start.date.month,
        start.date.day,
        start.time.hour,
        start.time.minute,
        start.second
    );
    id
}

/// Beginn aus der Kennung, Gegenstück zu [`recording_id`]; `None`, wenn sie keine ist.
#[must_use]
pub fn recording_start(id: &str) -> Option<DateTime> {
    if !valid_id(id) {
        return None;
    }
    let two = |from: usize| id[from..from + 2].parse::<u8>().ok();
    let date = Date::new(id[..4].parse().ok()?, two(4)?, two(6)?);
    let (time, second) = (Time::new(two(9)?, two(11)?), two(13)?);
    let valid = is_calendar_day(date) && time.hour < 24 && time.minute < 60 && second < 60;
    valid.then_some(DateTime { date, time, second })
}

/// Pfad zu einer Datei der Aufnahme: `<root>/aufnahmen/JJJJ-MM-TT/<id>.<ext>`.
#[must_use]
pub fn recording_path(root: &str, start: &DateTime, id: &str, extension: &str) -> TextBuf<96> {
    let mut path = TextBuf::new();
    let _ = write!(
        path,
        "{root}/aufnahmen/{:04}-{:02}-{:02}/{id}.{extension}",
        start.date.year, start.date.month, start.date.day
    );
    path
}

/// Verlauf einer Aufnahme: Beginn, Marker und Pausen. Zeiten in ms ab Beginn.
#[derive(Clone, Debug)]
pub struct Session {
    markers: [u32; MAX_MARKERS],
    marker_count: usize,
    pauses: [(u32, u32); MAX_PAUSES],
    pause_count: usize,
    /// Beginn der laufenden Pause.
    paused_since: Option<u32>,
    ended_ms: Option<u32>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

/// Stelle der Probe, die bei `at_ms` aufgenommen wurde, in einem Block aus `len` Proben, dessen
/// letzte Probe bei `end_ms` ankam.
#[must_use]
pub fn block_offset(at_ms: u32, end_ms: u32, len: usize) -> usize {
    let after = u64::from(end_ms.saturating_sub(at_ms)) * u64::from(SAMPLE_RATE) / 1000;
    len.saturating_sub(usize::try_from(after).unwrap_or(usize::MAX))
}

impl Session {
    /// Neue Aufnahme ab Zeitpunkt 0.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            markers: [0; MAX_MARKERS],
            marker_count: 0,
            pauses: [(0, 0); MAX_PAUSES],
            pause_count: 0,
            paused_since: None,
            ended_ms: None,
        }
    }

    /// Marker bei `at_ms`. Während einer Pause und nach dem Ende gibt es keinen
    /// Marker, ebenso bei vollem Speicher (`false`).
    pub fn mark(&mut self, at_ms: u32) -> bool {
        if self.paused_since.is_some()
            || self.ended_ms.is_some()
            || self.marker_count == MAX_MARKERS
        {
            return false;
        }
        self.markers[self.marker_count] = at_ms;
        self.marker_count += 1;
        true
    }

    /// Pause umschalten bei `at_ms`: beginnt eine Pause oder beendet die laufende.
    /// `false` nach dem Ende der Aufnahme. Ist der Speicher voll, wird trotzdem pausiert (die
    /// Anzeige zeigt es so), nur steht die Pause dann nicht in den Metadaten.
    pub fn toggle_pause(&mut self, at_ms: u32) -> bool {
        if self.ended_ms.is_some() {
            return false;
        }
        match self.paused_since.take() {
            Some(from) => {
                if self.pause_count < MAX_PAUSES {
                    self.pauses[self.pause_count] = (from, at_ms.max(from));
                    self.pause_count += 1;
                }
            }
            None => self.paused_since = Some(at_ms),
        }
        true
    }

    /// Beendet die Aufnahme bei `at_ms`; eine laufende Pause endet damit auch.
    pub fn finish(&mut self, at_ms: u32) {
        if self.ended_ms.is_some() {
            return;
        }
        if self.paused_since.is_some() {
            self.toggle_pause(at_ms);
        }
        self.ended_ms = Some(at_ms);
    }

    /// Ob gerade pausiert wird.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.paused_since.is_some()
    }

    /// Marker in ms ab Beginn.
    #[must_use]
    pub fn markers(&self) -> &[u32] {
        &self.markers[..self.marker_count]
    }

    /// Pausen als (von, bis) in ms ab Beginn.
    #[must_use]
    pub fn pauses(&self) -> &[(u32, u32)] {
        &self.pauses[..self.pause_count]
    }

    /// Gesamtdauer ab Beginn bis zum Ende, 0 vor `finish`.
    #[must_use]
    pub fn duration_ms(&self) -> u32 {
        self.ended_ms.unwrap_or(0)
    }

    /// Länge des Tons: Gesamtdauer ohne Pausen.
    #[must_use]
    pub fn audio_ms(&self) -> u32 {
        let paused: u32 = self.pauses().iter().map(|(from, to)| to - from).sum();
        self.duration_ms().saturating_sub(paused)
    }
}

/// Metadaten einer Aufnahme (Spezifikation 6).
#[derive(Clone, Copy, Debug)]
pub struct Metadata<'a> {
    /// Kennung, siehe [`recording_id`].
    pub id: &'a str,
    /// Beginn in Ortszeit.
    pub start: &'a DateTime,
    /// Ob die Uhr dabei von einem Zeitserver gestellt war; sonst ist `start` nur geschätzt.
    pub clock_ok: bool,
    /// Art.
    pub kind: Kind,
    /// Plugin-ID aus dem Manifest, `auto` ohne Auswahl.
    pub plugin: &'a str,
    /// Stand der Übertragung.
    pub sync: SyncState,
    /// Gesamtdauer in ms; 0, solange die Aufnahme läuft (siehe [`UNFINISHED`]).
    pub duration_ms: u32,
    /// Marker, siehe [`Session::markers`].
    pub markers: &'a [u32],
    /// Pausen, siehe [`Session::pauses`].
    pub pauses: &'a [(u32, u32)],
}

/// Steht im JSON, solange die Aufnahme läuft oder nachdem sie ohne Ende abgebrochen ist.
pub const UNFINISHED: &str = "\"dauer_ms\": 0,";

fn write_json_string(out: &mut impl Write, s: &str) -> fmt::Result {
    out.write_char('"')?;
    for c in s.chars() {
        match c {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32)?,
            c => out.write_char(c)?,
        }
    }
    out.write_char('"')
}

impl Metadata<'_> {
    /// Schreibt das JSON. Zeiten wie in [`Session`] beschrieben.
    ///
    /// # Errors
    ///
    /// Wenn `out` einen Fehler meldet.
    pub fn write_json(&self, out: &mut impl Write) -> fmt::Result {
        let s = self.start;
        let offset = berlin_offset_min(s);
        out.write_str("{\n  \"id\": ")?;
        write_json_string(out, self.id)?;
        write!(
            out,
            ",\n  \"start\": \"{:04}-{:02}-{:02}T{:02}:{:02}:{:02}+{:02}:{:02}\",\n  \"uhr_sicher\": {},\n  \"dauer_ms\": {},\n  \"art\": \"{}\",\n  \"plugin\": ",
            s.date.year,
            s.date.month,
            s.date.day,
            s.time.hour,
            s.time.minute,
            s.second,
            offset / 60,
            offset % 60,
            self.clock_ok,
            self.duration_ms,
            self.kind.as_str()
        )?;
        write_json_string(out, self.plugin)?;
        out.write_str(",\n  \"marker_ms\": [")?;
        for (i, m) in self.markers.iter().enumerate() {
            write!(out, "{}{m}", if i == 0 { "" } else { ", " })?;
        }
        out.write_str("],\n  \"pausen_ms\": [")?;
        for (i, (from, to)) in self.pauses.iter().enumerate() {
            write!(out, "{}[{from}, {to}]", if i == 0 { "" } else { ", " })?;
        }
        write!(out, "],\n  \"sync\": \"{}\"\n}}\n", self.sync.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rtc::from_unix_berlin;
    use std::string::String;

    // 2026-12-11 19:30:12 MEZ = 18:30:12 UTC
    const START_UNIX: u64 = 1_797_013_812;

    fn start() -> DateTime {
        from_unix_berlin(START_UNIX).unwrap()
    }

    #[test]
    fn wav_header_fields() {
        let h = wav_header(32_000);
        assert_eq!(&h[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(h[4..8].try_into().unwrap()), 32_036);
        assert_eq!(&h[8..16], b"WAVEfmt ");
        assert_eq!(u16::from_le_bytes(h[20..22].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(h[22..24].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(h[24..28].try_into().unwrap()), 16_000);
        assert_eq!(u32::from_le_bytes(h[28..32].try_into().unwrap()), 32_000);
        assert_eq!(u16::from_le_bytes(h[32..34].try_into().unwrap()), 2);
        assert_eq!(u16::from_le_bytes(h[34..36].try_into().unwrap()), 16);
        assert_eq!(&h[36..40], b"data");
        assert_eq!(u32::from_le_bytes(h[40..44].try_into().unwrap()), 32_000);
    }

    #[test]
    fn wav_header_does_not_overflow() {
        let h = wav_header(u32::MAX);
        assert_eq!(u32::from_le_bytes(h[4..8].try_into().unwrap()), u32::MAX);
    }

    #[test]
    fn id_and_path() {
        let dt = start();
        let id = recording_id(&dt, 0xa1b2);
        assert_eq!(id.as_str(), "20261211-193012-a1b2");
        assert_eq!(
            recording_path("/sdcard/cerebro", &dt, id.as_str(), "wav").as_str(),
            "/sdcard/cerebro/aufnahmen/2026-12-11/20261211-193012-a1b2.wav"
        );
        assert_eq!(recording_id(&dt, 7).as_str(), "20261211-193012-0007");
    }

    #[test]
    fn start_comes_back_from_the_id() {
        assert_eq!(recording_start("20261211-193012-a1b2"), Some(start()));
        for bad in [
            "",
            "20261211-193012",
            "20260231-193012-a1b2",
            "20261211-243012-a1b2",
            "20261211-196012-a1b2",
        ] {
            assert_eq!(recording_start(bad), None, "{bad}");
        }
    }

    #[test]
    fn unfinished_marks_only_running_recordings() {
        let dt = start();
        let json = |duration_ms| {
            let meta = Metadata {
                id: "20261211-193012-a1b2",
                start: &dt,
                clock_ok: true,
                kind: Kind::Note,
                plugin: "auto",
                sync: SyncState::Pending,
                duration_ms,
                markers: &[],
                pauses: &[],
            };
            let mut json = String::new();
            meta.write_json(&mut json).unwrap();
            json
        };
        assert!(json(0).contains(UNFINISHED));
        assert!(!json(10).contains(UNFINISHED));
    }

    #[test]
    fn without_codec_there_is_no_recording() {
        assert_eq!(choose_source(true, false), Some(Source::Microphone));
        assert_eq!(choose_source(true, true), Some(Source::Counter));
        assert_eq!(choose_source(false, true), Some(Source::Counter));
        assert_eq!(choose_source(false, false), None);
    }

    #[test]
    fn room_is_checked_at_every_threshold() {
        for min in [START_MIN_FREE, STOP_MIN_FREE, RESULT_MIN_FREE] {
            assert!(has_room(Some(min), min));
            assert!(has_room(Some(min + 1), min));
            assert!(!has_room(Some(min - 1), min), "{min}");
            assert!(!has_room(Some(0), min));
            assert!(has_room(None, min), "unbekannter Platz verhindert nichts");
        }
        // Was beginnen darf, endet nicht sofort wieder; danach bleibt Platz für das Transkript.
        const { assert!(START_MIN_FREE > STOP_MIN_FREE && STOP_MIN_FREE > RESULT_MIN_FREE) };
    }

    #[test]
    fn session_tracks_markers_and_pauses() {
        let mut s = Session::new();
        assert!(s.mark(12_040));
        assert!(s.toggle_pause(20_000));
        assert!(s.is_paused());
        assert!(!s.mark(21_000), "kein Marker während der Pause");
        assert!(s.toggle_pause(24_500));
        assert!(s.mark(30_115));
        s.finish(48_210);
        assert_eq!(s.markers(), [12_040, 30_115]);
        assert_eq!(s.pauses(), [(20_000, 24_500)]);
        assert_eq!(s.duration_ms(), 48_210);
        assert_eq!(s.audio_ms(), 43_710);
        assert!(!s.mark(49_000), "kein Marker nach dem Ende");
        assert!(!s.toggle_pause(49_000));
    }

    #[test]
    fn finish_ends_running_pause() {
        let mut s = Session::new();
        s.toggle_pause(1_000);
        s.finish(3_000);
        assert_eq!(s.pauses(), [(1_000, 3_000)]);
        assert_eq!(s.audio_ms(), 1_000);
        assert!(!s.is_paused());
    }

    #[test]
    fn session_limits_hold() {
        let mut s = Session::new();
        for i in 0..MAX_MARKERS {
            assert!(s.mark(u32::try_from(i).unwrap()));
        }
        assert!(!s.mark(999));
        for i in 0..MAX_PAUSES {
            let t = u32::try_from(i).unwrap() * 10;
            assert!(s.toggle_pause(t));
            assert!(s.toggle_pause(t + 5));
        }
        // Speicher voll: trotzdem Pause, sonst liefe der Ton hinter der Anzeige „PAUSE“ weiter.
        assert!(s.toggle_pause(10_000));
        assert!(s.is_paused());
        assert!(s.toggle_pause(10_005));
        assert!(!s.is_paused());
        assert_eq!(s.pauses().len(), MAX_PAUSES);
    }

    #[test]
    fn command_time_maps_into_the_block() {
        // Block mit 8192 Proben (512 ms), endet bei 1000 ms.
        assert_eq!(block_offset(1_000, 1_000, 8_192), 8_192);
        assert_eq!(block_offset(900, 1_000, 8_192), 8_192 - 1_600);
        assert_eq!(block_offset(488, 1_000, 8_192), 0);
        // Vor dem Block (schon geschrieben) und danach (Uhren weichen ab): an den Rand.
        assert_eq!(block_offset(0, 1_000, 8_192), 0);
        assert_eq!(block_offset(1_200, 1_000, 8_192), 8_192);
    }

    #[test]
    fn metadata_json_matches_spec_example() {
        let dt = start();
        let mut session = Session::new();
        session.mark(12_040);
        session.toggle_pause(20_000);
        session.toggle_pause(24_500);
        session.mark(30_115);
        session.finish(48_210);
        let meta = Metadata {
            id: "20261211-193012-a1b2",
            start: &dt,
            clock_ok: true,
            kind: Kind::Note,
            plugin: "auto",
            sync: SyncState::Pending,
            duration_ms: session.duration_ms(),
            markers: session.markers(),
            pauses: session.pauses(),
        };
        let mut json = String::new();
        meta.write_json(&mut json).unwrap();
        assert_eq!(
            json,
            "{\n  \"id\": \"20261211-193012-a1b2\",\n  \"start\": \"2026-12-11T19:30:12+01:00\",\n  \"uhr_sicher\": true,\n  \"dauer_ms\": 48210,\n  \"art\": \"notiz\",\n  \"plugin\": \"auto\",\n  \"marker_ms\": [12040, 30115],\n  \"pausen_ms\": [[20000, 24500]],\n  \"sync\": \"wartet\"\n}\n"
        );
    }

    #[test]
    fn metadata_json_uses_summer_offset_and_escapes() {
        let dt = from_unix_berlin(1_782_907_200).unwrap(); // 14:00 MESZ
        let mut session = Session::new();
        session.finish(1_000);
        let meta = Metadata {
            id: "x",
            start: &dt,
            clock_ok: true,
            kind: Kind::Question,
            plugin: "a\"b\\c\n",
            sync: SyncState::Confirmed,
            duration_ms: session.duration_ms(),
            markers: session.markers(),
            pauses: session.pauses(),
        };
        let mut json = String::new();
        meta.write_json(&mut json).unwrap();
        assert!(json.contains("T14:00:00+02:00"));
        assert!(json.contains("\"plugin\": \"a\\\"b\\\\c\\u000a\""));
        assert!(json.contains("\"art\": \"frage\""));
        assert!(json.contains("\"marker_ms\": []"));
        assert!(json.contains("\"sync\": \"bestaetigt\""));
    }
}
