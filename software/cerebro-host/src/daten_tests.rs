//! Prüft die Logik für Aufgaben und Termine aus der Firmware (`daten_logik.rs`).

#![allow(missing_docs, clippy::unwrap_used)]

// Die Firmware nutzt nicht jede Funktion im Test, und umgekehrt.
#[allow(dead_code)]
#[path = "../../firmware/src/daten_logik.rs"]
mod logik;

use logik::{
    Entry, Kind, appointments, next_item, open_tasks, parse_done, parse_einordnung, snippet,
};

const JSON: &str = r#"{"plugin":"auto","eintraege":[
 {"art":"termin","text":"Zahnarzt","faellig":"2026-12-22T09:30"},
 {"art":"aufgabe","text":"Milch kaufen","faellig":null},
 {"art":"aufgabe","text":"Steuer","faellig":"2026-12-31"},
 {"art":"notiz","text":"Idee: Dock aus Holz"},
 {"art":"erinnerung","text":"  "},
 {"art":"unbekannt","text":"Sonstiges"}]}"#;

fn entries() -> Vec<Entry> {
    parse_einordnung("20261220-101500-ab12", "2026-12-20T10:15:00+01:00", JSON)
}

#[test]
fn parses_entries_with_stable_ids() {
    let e = entries();
    assert_eq!(e.len(), 5); // der leere Text fällt weg, die Nummer zählt die Liste
    assert_eq!(e[0].id, "20261220-101500-ab12#0");
    assert_eq!(e[0].kind, Kind::Appointment);
    assert_eq!(e[0].due.as_deref(), Some("2026-12-22T09:30"));
    assert_eq!(e[1].due, None);
    assert_eq!(e[3].kind, Kind::Note);
    assert_eq!(e[4].id, "20261220-101500-ab12#5"); // Nummer bleibt die der Quelle
    assert_eq!(e[4].kind, Kind::Note); // unbekannte Art gilt als Notiz
    assert!(parse_einordnung("x", "y", "kaputt").is_empty());
    assert!(parse_einordnung("x", "y", r#"{"eintraege":3}"#).is_empty());
}

#[test]
fn next_item_is_the_earliest_future_due() {
    let e = entries();
    let none = parse_done("");
    let n = next_item(&e, &none, "2026-12-20T12:00").unwrap();
    assert_eq!(n.text, "Zahnarzt");
    // Termin vorbei: nächster ist die Steuer (nur Datum, gilt den ganzen Tag).
    let n = next_item(&e, &none, "2026-12-22T10:00").unwrap();
    assert_eq!(n.text, "Steuer");
    assert_eq!(
        next_item(&e, &none, "2026-12-31T23:59").unwrap().text,
        "Steuer"
    );
    assert!(next_item(&e, &none, "2027-01-01T00:00").is_none());
    // Erledigtes zählt nicht.
    let done = parse_done("20261220-101500-ab12#2\n");
    assert!(next_item(&e, &done, "2026-12-22T10:00").is_none());
}

#[test]
fn open_tasks_sort_by_due_then_newest_first() {
    let mut e = entries();
    e.extend(parse_einordnung(
        "20261221-080000-cd34",
        "2026-12-21T08:00:00+01:00",
        r#"{"eintraege":[{"art":"aufgabe","text":"Post holen"}]}"#,
    ));
    let none = parse_done("");
    let tasks: Vec<_> = open_tasks(&e, &none)
        .iter()
        .map(|t| t.text.as_str())
        .collect();
    // Steuer hat Fälligkeit; danach ohne Fälligkeit die neuere Aufnahme zuerst.
    assert_eq!(tasks, ["Steuer", "Post holen", "Milch kaufen"]);
    let done = parse_done(" 20261220-101500-ab12#2 \n\n");
    let tasks: Vec<_> = open_tasks(&e, &done)
        .iter()
        .map(|t| t.text.as_str())
        .collect();
    assert_eq!(tasks, ["Post holen", "Milch kaufen"]);
    // Termine und Notizen lassen sich nicht abhaken und erscheinen nicht.
    assert!(!e[0].can_be_done() && !e[3].can_be_done());
}

#[test]
fn due_parts_accepts_only_valid_forms() {
    use logik::due_parts;
    assert_eq!(due_parts("2026-12-22"), Some(((2026, 12, 22), None)));
    assert_eq!(
        due_parts("2026-12-22T09:30"),
        Some(((2026, 12, 22), Some((9, 30))))
    );
    for bad in [
        "",
        "2026-13-01",
        "2026-12-32",
        "2026-02-31",
        "2027-02-29T09:30",
        "2026/12/22",
        "2026-12-22T24:00",
        "2026-12-22T9:30",
        "2026-12-22 09:30",
        "morgen",
    ] {
        assert_eq!(due_parts(bad), None, "{bad}");
    }
}

#[test]
fn appointments_are_sorted_and_names_are_stable() {
    let mut e = entries();
    e.push(Entry {
        id: "x#0".into(),
        kind: Kind::Appointment,
        text: "Ohne Datum".into(),
        due: None,
        recorded: "2026-12-21T08:00:00+01:00".into(),
    });
    e.push(Entry {
        id: "x#1".into(),
        kind: Kind::Appointment,
        text: "Früher".into(),
        due: Some("2026-12-21".into()),
        recorded: String::new(),
    });
    let texts = |today| -> Vec<&str> {
        appointments(&e, today)
            .iter()
            .map(|a| a.text.as_str())
            .collect()
    };
    assert_eq!(texts("2026-12-21"), ["Früher", "Zahnarzt", "Ohne Datum"]);
    // Vergangene fallen weg, sonst verdrängen sie in der Web-Ansicht die kommenden.
    assert_eq!(texts("2026-12-22"), ["Zahnarzt", "Ohne Datum"]);
    assert_eq!(Kind::Task.name(), "aufgabe");
    assert_eq!(Kind::Appointment.name(), "termin");
    assert_eq!(Kind::Reminder.name(), "erinnerung");
    assert_eq!(Kind::Note.name(), "notiz");
}

#[test]
fn snippet_cuts_around_the_hit() {
    let text = "Heute muss ich unbedingt noch Milch und Brot kaufen, danach zum Zahnarzt und dann nach Hause fahren.";
    let s = snippet(text, "milch").unwrap();
    assert!(s.contains("Milch"));
    assert!(s.starts_with("Heute muss")); // weniger als 30 Zeichen davor
    assert!(s.chars().count() <= "milch".len() + 60);
    assert_eq!(snippet(text, "kaffee"), None);
    // Groß- und Kleinschreibung, Umlaute.
    assert!(snippet("Äpfel und Birnen", "äpfel").is_some());
    // Ein Zeichen, das beim Kleinschreiben länger wird (İ: 2 Byte mehr), verschiebt nichts.
    let s = snippet("İstanbul ist schön, sagt Anna", "anna").unwrap();
    assert!(s.ends_with("Anna"));
}
