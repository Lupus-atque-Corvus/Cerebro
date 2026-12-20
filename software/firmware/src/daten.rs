//! Aufgaben und Termine von der Karte: liest alle `<id>.einordnung.json`, merkt Erledigtes in
//! `/cerebro/erledigt.txt` (eine Kennung je Zeile, nur anhängen).
//!
//! shortcut: Jeder Aufruf liest alle Einordnungen neu (Verzeichnisse der Karte, je Datei
//! wenige hundert Byte); bei einigen Tausend Aufnahmen wird das langsam. Aufrüsten mit einem
//! Zwischenspeicher, der nur neue Dateien liest.

use std::collections::HashSet;
use std::fs;

use crate::aufnahme::ROOT;
use crate::daten_logik::{Entry, parse_done, parse_einordnung};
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
    files.sort();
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

use std::sync::{Arc, Mutex};

use cerebro_core::ui::data::{Date, NextItem, NextKind, Task, Time};

use crate::daten_logik::{Kind, due_parts, next_item, open_tasks};

/// Stand der Einträge und der erledigten Kennungen.
#[derive(Default)]
pub struct Snapshot {
    entries: Vec<Entry>,
    done: HashSet<String>,
}

static SNAPSHOT: Mutex<Option<Arc<Snapshot>>> = Mutex::new(None);

/// Liest die Karte neu. Nicht während einer Aufnahme aufrufen (Kartenzugriff).
pub fn refresh() {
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
        Some(NextItem {
            kind: if e.kind == Kind::Appointment {
                NextKind::Appointment
            } else {
                NextKind::Task
            },
            time: e
                .due
                .as_deref()
                .and_then(due_parts)
                .and_then(|(_, t)| t)
                .map(|(h, m)| Time { hour: h, minute: m }),
            text: &e.text,
        })
    });
    View { tasks, next }
}
