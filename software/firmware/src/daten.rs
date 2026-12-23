//! Aufgaben und Termine von der Karte: liest alle `<id>.einordnung.json`, merkt Erledigtes in
//! `/cerebro/erledigt.txt` (eine Kennung je Zeile, nur anhängen).
//!
//! shortcut: Jeder Aufruf liest alle Einordnungen neu (Verzeichnisse der Karte, je Datei
//! wenige hundert Byte); bei einigen Tausend Aufnahmen wird das langsam. Aufrüsten mit einem
//! Zwischenspeicher, der nur neue Dateien liest.

use std::collections::HashSet;
use std::fs;
use std::io::Write as _;

use cerebro_core::web::valid_id;

use crate::aufnahme::ROOT;
use crate::daten_logik::{Entry, appointments, parse_done, parse_einordnung, snippet};
use crate::sd::MOUNT_POINT;

/// Größe der Liste der erledigten Kennungen, die gelesen wird (genug für Tausende).
const MAX_DONE_BYTES: u64 = 256 * 1024;

fn root() -> String {
    format!("{MOUNT_POINT}{ROOT}")
}

/// Alle Einträge aller Einordnungen, älteste Aufnahme zuerst.
pub fn load_entries() -> Vec<Entry> {
    let mut out = Vec::new();
    let Ok(days) = fs::read_dir(format!("{}/aufnahmen", root())) else {
        return out;
    };
    let mut files: Vec<_> = days
        .flatten()
        .filter_map(|d| fs::read_dir(d.path()).ok())
        .flat_map(|d| d.flatten())
        .map(|f| f.path())
        .filter(|p| p.to_str().is_some_and(|s| s.ends_with(".einordnung.json")))
        .collect();
    // Nicht `sort`: Das legt ab 21 Einträgen 4 KB auf den Stapel (Haupttask: 8 KB).
    files.sort_unstable();
    for path in files {
        let Some(stem) = path
            .to_str()
            .and_then(|s| s.strip_suffix(".einordnung.json"))
        else {
            continue;
        };
        let id = stem.rsplit('/').next().unwrap_or(stem);
        let recorded = fs::read_to_string(format!("{stem}.json"))
            .ok()
            .map(|j| crate::ki_antwort::meta(&j).2)
            .unwrap_or_default();
        if let Ok(json) = fs::read_to_string(&path) {
            out.extend(parse_einordnung(id, &recorded, &json));
        }
    }
    out
}

/// Kennungen der erledigten Einträge.
pub fn load_done() -> HashSet<String> {
    let path = format!("{}/erledigt.txt", root());
    match fs::metadata(&path) {
        Ok(m) if m.len() <= MAX_DONE_BYTES => fs::read_to_string(&path)
            .map(|t| parse_done(&t))
            .unwrap_or_default(),
        _ => HashSet::new(),
    }
}

use std::sync::{Arc, Mutex, PoisonError};

use cerebro_core::ui::data::{Date, NextItem, NextKind, Task, Time};

use crate::daten_logik::{Kind, due_parts, next_item, open_tasks};

/// Stand der Einträge und der erledigten Kennungen.
#[derive(Default)]
pub struct Snapshot {
    entries: Vec<Entry>,
    done: HashSet<String>,
}

impl Snapshot {
    /// Offene Aufgaben und Erinnerungen, nach Fälligkeit.
    pub fn tasks(&self) -> Vec<&Entry> {
        open_tasks(&self.entries, &self.done)
    }

    /// Termine ab `today` (`JJJJ-MM-TT`), nach Fälligkeit.
    pub fn appointments(&self, today: &str) -> Vec<&Entry> {
        appointments(&self.entries, today)
    }

    /// Einträge einer Aufnahme, in der Reihenfolge der Einordnung.
    pub fn of_recording(&self, id: &str) -> Vec<&Entry> {
        self.entries
            .iter()
            .filter(|e| e.id.strip_prefix(id).is_some_and(|r| r.starts_with('#')))
            .collect()
    }
}

static SNAPSHOT: Mutex<Option<Arc<Snapshot>>> = Mutex::new(None);
/// Ein Schreiber zur Zeit: Gerät und Web-Ansicht haken ab, die Einordnung lädt neu. Ohne
/// Sperre ersetzt der eine Stand den anderen, und ein Haken verschwindet aus der Anzeige.
static WRITER: Mutex<()> = Mutex::new(());

/// Liest die Karte neu. Nicht während einer Aufnahme aufrufen (Kartenzugriff).
pub fn refresh() {
    let _writer = WRITER.lock().unwrap_or_else(PoisonError::into_inner);
    let snap = Arc::new(Snapshot {
        entries: load_entries(),
        done: load_done(),
    });
    log::info!("Daten: {} Einträge geladen", snap.entries.len());
    if let Ok(mut slot) = SNAPSHOT.lock() {
        *slot = Some(snap);
    }
}

/// Letzter geladener Stand, leer vor dem ersten [`refresh`].
pub fn snapshot() -> Arc<Snapshot> {
    SNAPSHOT
        .lock()
        .ok()
        .and_then(|s| s.clone())
        .unwrap_or_default()
}

/// Für die Oberfläche aufbereitet: offene Aufgaben und nächster Eintrag.
pub struct View<'a> {
    /// Offene Aufgaben, nach Fälligkeit.
    pub tasks: Vec<Task<'a>>,
    /// Nächster Termin oder nächste Aufgabe; `None`, solange die Uhrzeit fehlt.
    pub next: Option<NextItem<'a>>,
}

/// Baut die Ansicht für `now`; ohne Datum gibt es nur die Aufgabenliste.
pub fn view<'a>(snap: &'a Snapshot, today: Option<Date>, now: Option<Time>) -> View<'a> {
    let tasks = open_tasks(&snap.entries, &snap.done)
        .into_iter()
        .map(|e| Task {
            text: &e.text,
            due: e
                .due
                .as_deref()
                .and_then(due_parts)
                .map(|((y, m, d), _)| Date::new(y, m, d)),
        })
        .collect();
    let next = today.zip(now).and_then(|(d, t)| {
        let now = format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}",
            d.year, d.month, d.day, t.hour, t.minute
        );
        let e = next_item(&snap.entries, &snap.done, &now)?;
        let due = e.due.as_deref().and_then(due_parts);
        Some(NextItem {
            kind: if e.kind == Kind::Appointment {
                NextKind::Appointment
            } else {
                NextKind::Task
            },
            date: due.map(|((y, m, d), _)| Date::new(y, m, d)),
            time: due
                .and_then(|(_, t)| t)
                .map(|(h, m)| Time { hour: h, minute: m }),
            text: &e.text,
        })
    });
    View { tasks, next }
}

/// Hakt einen offenen Eintrag ab: hängt die Kennung an `erledigt.txt` und merkt sie im
/// Stand. Nur Kennungen von Aufgaben und Erinnerungen aus dem Stand gehen durch, damit nichts
/// anderes in die Datei kommt.
///
/// # Errors
///
/// Wenn die Kennung unbekannt oder nicht abhakbar ist, oder die Karte nicht schreibbar.
pub fn mark_done(id: &str) -> std::io::Result<()> {
    let _writer = WRITER.lock().unwrap_or_else(PoisonError::into_inner);
    let snap = snapshot();
    if !snap.entries.iter().any(|e| e.id == id && e.can_be_done()) {
        return Err(std::io::Error::other("unbekannter Eintrag"));
    }
    if snap.done.contains(id) {
        return Ok(());
    }
    let writing = crate::sd::write_lock();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{}/erledigt.txt", root()))?;
    writeln!(file, "{id}")?;
    file.sync_all()?;
    drop(writing);
    let mut done = snap.done.clone();
    done.insert(id.to_owned());
    let next = Arc::new(Snapshot {
        entries: snap.entries.clone(),
        done,
    });
    if let Ok(mut slot) = SNAPSHOT.lock() {
        *slot = Some(next);
    }
    Ok(())
}

/// Aufnahme für die Listen der Web-Ansicht und der App.
pub struct Recording {
    /// Kennung.
    pub id: String,
    /// Beginn (Ortszeit, ISO).
    pub start: String,
    /// Dauer in ms.
    pub duration_ms: u64,
    /// `notiz` oder `frage`.
    pub kind: String,
    /// Plugin-Kennung.
    pub plugin: String,
    /// Der Ton liegt noch auf der Karte.
    pub has_audio: bool,
    /// Beginn des Transkripts, höchstens 80 Zeichen.
    pub preview: Option<String>,
}

/// Pfad einer Datei der Aufnahme (`wav`, `json`, `txt`, `einordnung.json`); `None`, wenn die
/// Kennung nicht wie eine aussieht.
pub fn path_of(id: &str, ext: &str) -> Option<String> {
    valid_id(id).then(|| {
        format!(
            "{}/aufnahmen/{}-{}-{}/{id}.{ext}",
            root(),
            &id[..4],
            &id[4..6],
            &id[6..8]
        )
    })
}

/// Kennungen aller Aufnahmen, neueste zuerst.
fn recording_ids() -> Vec<String> {
    let Ok(days) = fs::read_dir(format!("{}/aufnahmen", root())) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = days
        .flatten()
        .filter_map(|d| fs::read_dir(d.path()).ok())
        .flat_map(|d| d.flatten())
        .filter_map(|f| {
            let name = f.file_name().into_string().ok()?;
            let id = name.strip_suffix(".json")?;
            valid_id(id).then(|| id.to_owned())
        })
        .collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids
}

/// Die `limit` neuesten Aufnahmen.
pub fn list_recordings(limit: usize) -> Vec<Recording> {
    recording_ids()
        .into_iter()
        .take(limit)
        .filter_map(|id| {
            let meta: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(path_of(&id, "json")?).ok()?).ok()?;
            let text = |k: &str, d: &str| {
                meta.get(k)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(d)
                    .to_owned()
            };
            let preview = transcript(&id).map(|t| t.chars().take(80).collect());
            Some(Recording {
                start: text("start", ""),
                duration_ms: meta
                    .get("dauer_ms")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0),
                kind: text("art", "notiz"),
                plugin: text("plugin", "auto"),
                has_audio: fs::metadata(path_of(&id, "wav")?).is_ok(),
                preview,
                id,
            })
        })
        .collect()
}

/// Transkript einer Aufnahme, falls vorhanden.
pub fn transcript(id: &str) -> Option<String> {
    fs::read_to_string(path_of(id, "txt")?).ok()
}

/// Treffer der Suche: Kennung und Ausschnitt um die Fundstelle.
pub struct Hit {
    /// Kennung.
    pub id: String,
    /// Ausschnitt.
    pub snippet: String,
}

/// Sucht `query` in den Transkripten der neuesten `scan` Aufnahmen; höchstens `limit` Treffer.
///
/// shortcut: Stichwortsuche ohne Index, liest jedes Transkript; bei Tausenden Aufnahmen wird das
/// langsam, dann `scan` begrenzen oder einen Index auf der Karte anlegen.
pub fn search(query: &str, scan: usize, limit: usize) -> Vec<Hit> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for id in recording_ids().into_iter().take(scan) {
        let Some(text) = transcript(&id) else {
            continue;
        };
        if let Some(snippet) = snippet(&text, &needle) {
            hits.push(Hit { id, snippet });
            if hits.len() >= limit {
                break;
            }
        }
    }
    hits
}
