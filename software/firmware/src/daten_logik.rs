//! Reine Logik für Aufgaben und Termine aus den Einordnungen (ohne Karte, ohne Hardware).
//!
//! Liegt als eigene Datei, damit der Host (`cerebro-host`, `daten_tests.rs`) sie per `#[path]`
//! einbindet und prüft: Die Firmware lässt auf dem PC keine Tests laufen. Darf nur `std`,
//! `serde_json` und `cerebro-core` benutzen.

use std::collections::HashSet;

use cerebro_core::rtc::is_calendar_day;
use cerebro_core::ui::data::Date;
use serde_json::Value;

/// Art eines Eintrags, wie sie die Einordnung liefert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Aufgabe.
    Task,
    /// Termin.
    Appointment,
    /// Erinnerung.
    Reminder,
    /// Notiz ohne Termin und ohne Erledigt-Zustand.
    Note,
}

impl Kind {
    /// Name in der Einordnung und in der Web-Schnittstelle.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Task => "aufgabe",
            Self::Appointment => "termin",
            Self::Reminder => "erinnerung",
            Self::Note => "notiz",
        }
    }

    fn parse(s: &str) -> Self {
        match s {
            "aufgabe" => Self::Task,
            "termin" => Self::Appointment,
            "erinnerung" => Self::Reminder,
            _ => Self::Note,
        }
    }
}

/// Ein Eintrag aus einer Einordnung.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// `<Aufnahme-Kennung>#<Nummer>`, stabil, solange die Einordnung bleibt.
    pub id: String,
    /// Art.
    pub kind: Kind,
    /// Text.
    pub text: String,
    /// Fälligkeit `JJJJ-MM-TT` oder `JJJJ-MM-TTTHH:MM`.
    pub due: Option<String>,
    /// Beginn der Aufnahme (Ortszeit, ISO), zum Sortieren der Einträge ohne Fälligkeit.
    pub recorded: String,
}

impl Entry {
    /// Aufgaben und Erinnerungen lassen sich abhaken, Termine und Notizen nicht.
    pub const fn can_be_done(&self) -> bool {
        matches!(self.kind, Kind::Task | Kind::Reminder)
    }
}

/// Einträge einer Einordnung (`{"plugin":…, "eintraege":[…]}`); Unbrauchbares fällt weg.
pub fn parse_einordnung(recording_id: &str, recorded: &str, json: &str) -> Vec<Entry> {
    let Ok(v) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let Some(list) = v.get("eintraege").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let text = e.get("text")?.as_str()?.trim();
            if text.is_empty() {
                return None;
            }
            Some(Entry {
                id: format!("{recording_id}#{i}"),
                kind: Kind::parse(e.get("art").and_then(Value::as_str).unwrap_or("notiz")),
                text: text.to_owned(),
                due: e.get("faellig").and_then(Value::as_str).map(str::to_owned),
                recorded: recorded.to_owned(),
            })
        })
        .collect()
}

/// Kennungen aus der Datei `erledigt.txt` (eine je Zeile).
pub fn parse_done(text: &str) -> HashSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Nächster anstehender Eintrag mit Fälligkeit ab `now` (`JJJJ-MM-TTTHH:MM`): Termine,
/// Aufgaben und Erinnerungen, nicht erledigt. Ein Eintrag nur mit Datum gilt den ganzen Tag.
pub fn next_item<'a>(entries: &'a [Entry], done: &HashSet<String>, now: &str) -> Option<&'a Entry> {
    entries
        .iter()
        .filter(|e| e.kind != Kind::Note && !done.contains(&e.id))
        .filter(|e| e.due.as_deref().is_some_and(|d| !is_past(d, now)))
        .min_by(|a, b| a.due.cmp(&b.due).then_with(|| a.id.cmp(&b.id)))
}

/// Liegt die Fälligkeit vor `now`? Nur Datum: vorbei, wenn der Tag vorbei ist.
fn is_past(due: &str, now: &str) -> bool {
    if due.len() == 10 {
        due < now.get(..10).unwrap_or(now)
    } else {
        due < now
    }
}

/// Offene Aufgaben und Erinnerungen: zuerst nach Fälligkeit, dann die ohne Fälligkeit, neueste
/// Aufnahme zuerst.
pub fn open_tasks<'a>(entries: &'a [Entry], done: &HashSet<String>) -> Vec<&'a Entry> {
    let mut out: Vec<&Entry> = entries
        .iter()
        .filter(|e| e.can_be_done() && !done.contains(&e.id))
        .collect();
    sort_by_due(&mut out);
    out
}

/// Termine ab `today` (`JJJJ-MM-TT`) nach Fälligkeit, die ohne Fälligkeit zuletzt (neueste
/// Aufnahme zuerst).
pub fn appointments<'a>(entries: &'a [Entry], today: &str) -> Vec<&'a Entry> {
    let mut out: Vec<&Entry> = entries
        .iter()
        .filter(|e| e.kind == Kind::Appointment)
        .filter(|e| {
            e.due
                .as_deref()
                .is_none_or(|d| d.get(..10).unwrap_or(d) >= today)
        })
        .collect();
    sort_by_due(&mut out);
    out
}

fn sort_by_due(out: &mut [&Entry]) {
    // Nicht `sort_by`: Das legt ab 21 Einträgen 4 KB auf den Stapel (Haupttask: 8 KB). Die
    // Kennung macht die Reihenfolge eindeutig.
    out.sort_unstable_by(|a, b| match (&a.due, &b.due) {
        (Some(x), Some(y)) => x.cmp(y).then_with(|| a.id.cmp(&b.id)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => b.recorded.cmp(&a.recorded).then_with(|| a.id.cmp(&b.id)),
    });
}

/// Ausschnitt um die erste Fundstelle von `needle` in `text` (ohne Beachtung der Groß- und
/// Kleinschreibung): 30 Zeichen davor, danach so viel wie das Suchwort plus 60 Zeichen.
/// `needle` muss schon kleingeschrieben und nicht leer sein.
pub fn snippet(text: &str, needle: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let pos = lower.find(needle)?;
    // Die Position stammt aus dem kleingeschriebenen Text; bei Zeichen, die beim Umwandeln
    // ihre Länge ändern, zählt hier die Zahl der Zeichen davor.
    let before = lower[..pos].chars().count();
    Some(
        text.chars()
            .skip(before.saturating_sub(30))
            .take(needle.chars().count() + 60)
            .collect(),
    )
}

/// Datum (Jahr, Monat, Tag) und optional Uhrzeit (Stunde, Minute).
pub type DueParts = ((u16, u8, u8), Option<(u8, u8)>);

/// Zerlegt eine Fälligkeit, siehe [`DueParts`].
pub fn due_parts(due: &str) -> Option<DueParts> {
    let num = |s: Option<&str>| s?.parse::<u16>().ok();
    let date = due.get(..10)?;
    let year = num(date.get(..4))?;
    let month = u8::try_from(num(date.get(5..7))?).ok()?;
    let day = u8::try_from(num(date.get(8..10))?).ok()?;
    if date.as_bytes()[4] != b'-'
        || date.as_bytes()[7] != b'-'
        || !is_calendar_day(Date::new(year, month, day))
    {
        return None;
    }
    let time = match due.get(10..) {
        None | Some("") => None,
        Some(rest) => {
            let rest = rest.strip_prefix('T')?;
            let hour = u8::try_from(num(rest.get(..2))?).ok()?;
            let minute = u8::try_from(num(rest.get(3..5))?).ok()?;
            if rest.as_bytes().get(2) != Some(&b':') || hour > 23 || minute > 59 {
                return None;
            }
            Some((hour, minute))
        }
    };
    Some(((year, month, day), time))
}
