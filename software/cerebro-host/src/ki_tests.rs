//! Prüft die Auswertung der OpenAI-Antworten aus der Firmware (`ki_antwort.rs`). Die Datei
//! wird eingebunden, weil die Firmware auf dem PC nicht testbar ist.

#![allow(missing_docs, clippy::unwrap_used)]

// Die Firmware nutzt nicht jede Funktion im Test, und umgekehrt.
#[allow(dead_code)]
#[path = "../../firmware/src/ki_antwort.rs"]
mod antwort;

use std::time::{Duration, Instant};

use antwort::Failure;
use serde_json::json;

#[test]
fn reads_transcript_text() {
    assert_eq!(
        antwort::transcript_text(br#"{"text":"  Milch kaufen. ","languages":[{"code":"de"}]}"#)
            .as_deref(),
        Some("Milch kaufen.")
    );
    assert_eq!(antwort::transcript_text(b"kein json"), None);
    assert_eq!(antwort::transcript_text(br#"{"foo":1}"#), None);
}

#[test]
fn reads_chat_content_and_tokens() {
    let body = br#"{"choices":[{"message":{"content":"{}"}}],"usage":{"prompt_tokens":120,"completion_tokens":30}}"#;
    assert_eq!(
        antwort::chat_content(body),
        Some(("{}".to_owned(), 120, 30))
    );
    // Ohne Nutzungsangabe zählt null, die Antwort bleibt brauchbar.
    let no_usage = br#"{"choices":[{"message":{"content":"x"}}]}"#;
    assert_eq!(
        antwort::chat_content(no_usage),
        Some(("x".to_owned(), 0, 0))
    );
    assert_eq!(antwort::chat_content(br#"{"choices":[]}"#), None);
}

#[test]
fn error_code_never_contains_the_message() {
    let body = br#"{"error":{"message":"Incorrect API key provided: sk-proj-****abcd","type":"invalid_request_error","code":"invalid_api_key"}}"#;
    let text = antwort::error_code(body);
    assert_eq!(text, "invalid_request_error/invalid_api_key");
    assert!(!text.contains("sk-"));
    // Ein Wert mit Sonderzeichen (etwa ein Schlüsselrest) wird nicht übernommen.
    let evil = br#"{"error":{"type":"sk-proj-abc def","code":null}}"#;
    assert_eq!(antwort::error_code(evil), "-/-");
    assert_eq!(antwort::error_code(b"<html>"), "-/-");
}

#[test]
fn entries_survive_code_blocks_and_prose() {
    let content = "Hier das Ergebnis:\n```json\n{\"eintraege\":[\
        {\"art\":\"aufgabe\",\"text\":\"Milch kaufen\",\"faellig\":\"2026-12-21\",\"sicher\":true},\
        {\"art\":\"termin\",\"text\":\"Zahnarzt\",\"faellig\":\"2026-12-22T09:30\",\"sicher\":true}]}\n```";
    let list = antwort::entries(content, true).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["faellig"], "2026-12-21");
    assert_eq!(list[1]["faellig"], "2026-12-22T09:30");
}

#[test]
fn entries_are_sanitized() {
    let long = "x".repeat(1000);
    let content = json!({"eintraege": [
        {"art": "unbekannt", "text": "A", "faellig": "morgen", "sicher": true},
        {"art": "aufgabe", "text": "   "},
        {"art": "aufgabe"},
        {"art": "notiz", "text": long, "faellig": "2026-13-99x", "sicher": true},
        {"text": "ohne Art", "faellig": null},
        {"art": "termin", "text": "Uhr", "faellig": "2026-12-22T25:00", "sicher": true},
        {"art": "termin", "text": "Monat", "faellig": "2026-13-01", "sicher": true},
    ]})
    .to_string();
    let list = antwort::entries(&content, true).unwrap();
    assert_eq!(list.len(), 5);
    assert!(list[3]["faellig"].is_null() && list[4]["faellig"].is_null()); // 25:00, Monat 13
    assert_eq!(list[0]["art"], "notiz"); // unbekannte Art
    assert!(list[0]["faellig"].is_null()); // „morgen“ ist kein Datum
    assert_eq!(list[1]["text"].as_str().unwrap().chars().count(), 300);
    assert!(list[1]["faellig"].is_null());
    assert_eq!(list[2]["art"], "notiz");
}

#[test]
fn entries_reject_non_json_and_cap_count() {
    assert!(antwort::entries("Ich kann das nicht.", true).is_none());
    assert!(antwort::entries(r#"{"andere":1}"#, true).is_none());
    let many: Vec<_> = (0..=antwort::MAX_ENTRIES)
        .map(|i| json!({"art":"notiz","text":format!("n{i}")}))
        .collect();
    let content = json!({"eintraege": many}).to_string();
    assert_eq!(
        antwort::entries(&content, true).unwrap().len(),
        antwort::MAX_ENTRIES
    );
    // Leere Liste ist gültig: Aufnahme ohne Inhalt.
    assert_eq!(
        antwort::entries(r#"{"eintraege":[]}"#, true).unwrap().len(),
        0
    );
}

#[test]
fn plugin_instruction_and_meta() {
    let manifest = r#"{"plugins":[{"id":"einkauf","name":"Einkauf","anweisung":"Nur Artikel"}]}"#;
    assert_eq!(
        antwort::plugin_instruction(manifest, "einkauf").as_deref(),
        Some("Nur Artikel")
    );
    assert_eq!(antwort::plugin_instruction(manifest, "auto"), None);
    assert_eq!(antwort::plugin_instruction("", "auto"), None);
    assert!(antwort::system_prompt(Some("Nur Artikel")).ends_with("Nur Artikel"));
    assert_eq!(
        antwort::meta(r#"{"art":"frage","plugin":"einkauf","start":"2026-12-11T19:30:12+01:00"}"#),
        (
            "frage".into(),
            "einkauf".into(),
            "2026-12-11T19:30:12+01:00".into(),
            true
        )
    );
    assert_eq!(antwort::meta("kaputt").0, "notiz");
    assert!(antwort::meta(r#"{"uhr_sicher": true}"#).3);
    assert!(!antwort::meta(r#"{"uhr_sicher": false}"#).3);
}

#[test]
fn chat_body_is_valid_json_with_both_messages() {
    let body: serde_json::Value = serde_json::from_str(&antwort::chat_body(
        "gpt-6-luna",
        "sys \"x\"",
        "nutzer\nzeile",
    ))
    .unwrap();
    assert_eq!(body["model"], "gpt-6-luna");
    assert_eq!(body["messages"][0]["content"], "sys \"x\"");
    assert_eq!(body["messages"][1]["content"], "nutzer\nzeile");
}

#[test]
fn api_address_must_be_https_or_local() {
    assert!(antwort::base_allowed("https://api.openai.com/v1"));
    assert!(antwort::base_allowed("http://192.168.1.10:8766/v1"));
    assert!(antwort::base_allowed("http://172.20.10.2:8766/v1"));
    assert!(antwort::base_allowed("http://10.0.0.5/v1"));
    assert!(!antwort::base_allowed("http://api.openai.com/v1"));
    assert!(!antwort::base_allowed("http://8.8.8.8/v1"));
    assert!(!antwort::base_allowed("http://172.32.0.1/v1"));
    assert!(!antwort::base_allowed(
        "http://192.168.1.10.evil.example/v1"
    ));
    assert!(!antwort::base_allowed("httpx://evil.example"));
    assert!(!antwort::base_allowed("https://"));
    assert!(!antwort::base_allowed("https://a b"));
}

#[test]
fn model_names_are_restricted() {
    assert!(antwort::model_name_ok("gpt-6-luna"));
    assert!(antwort::model_name_ok("gpt-4o-mini-transcribe"));
    assert!(!antwort::model_name_ok(""));
    assert!(!antwort::model_name_ok("a\"b"));
    assert!(!antwort::model_name_ok(&"x".repeat(65)));
}

#[test]
fn einordnung_file_matches_the_host_format() {
    let list =
        antwort::entries(r#"{"eintraege":[{"art":"aufgabe","text":"Milch"}]}"#, true).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&antwort::einordnung_json("auto", list)).unwrap();
    assert_eq!(v["plugin"], "auto");
    assert_eq!(v["eintraege"][0]["text"], "Milch");
}

/// Fälligkeit und Text eines Eintrags nach der Prüfung.
fn checked(entry: &serde_json::Value, clock_ok: bool) -> (Option<String>, String) {
    let content = json!({"eintraege": [entry]}).to_string();
    let list = antwort::entries(&content, clock_ok).unwrap();
    (
        list[0]["faellig"].as_str().map(str::to_owned),
        list[0]["text"].as_str().unwrap().to_owned(),
    )
}

#[test]
fn only_real_calendar_days_become_a_date() {
    for (day, ok) in [
        ("2027-02-31", false),
        ("2027-02-29", false),
        ("2026-04-31T09:00", false),
        ("2028-02-29", true),
        ("2026-12-31T23:59", true),
    ] {
        let entry = json!({"text": "x", "faellig": day, "sicher": true});
        assert_eq!(checked(&entry, true).0.is_some(), ok, "{day}");
    }
}

#[test]
fn unsure_times_stay_in_the_text_without_a_date() {
    let mut entry = json!({
        "text": "Reifen wechseln", "faellig": "2026-12-28", "zeitangabe": "irgendwann nächste Woche"
    });
    let expected = (
        None,
        "Reifen wechseln (irgendwann nächste Woche)".to_owned(),
    );
    assert_eq!(checked(&entry, true), expected, "ohne Feld sicher");
    entry["sicher"] = json!(false);
    assert_eq!(checked(&entry, true), expected);
    entry["sicher"] = json!(true);
    assert_eq!(
        checked(&entry, true),
        (Some("2026-12-28".into()), "Reifen wechseln".into())
    );
    // Falsche Uhr bei der Aufnahme: Auch ein sicheres „morgen“ ergibt kein Datum.
    assert_eq!(checked(&entry, false), expected);
    // Steht die Angabe schon im Text, kommt sie nicht doppelt.
    entry["text"] = json!("Irgendwann nächste Woche Reifen wechseln");
    assert_eq!(
        checked(&entry, false).1,
        "Irgendwann nächste Woche Reifen wechseln"
    );
}

#[test]
fn time_survives_cutting_long_texts() {
    let entry = json!({"text": "x".repeat(400), "zeitangabe": "bald", "sicher": false});
    assert!(checked(&entry, true).1.ends_with("x (bald)"));
    let entry = json!({"text": "a", "zeitangabe": "y".repeat(400), "sicher": false});
    assert!(checked(&entry, true).1.chars().count() < 100);
}

#[test]
fn prompt_names_the_weekday_and_the_next_days() {
    let prompt = antwort::user_prompt("2026-12-21T19:30:12+01:00", "auto", "Morgen Zahnarzt");
    for part in [
        "Aufnahmezeitpunkt: 2026-12-21T19:30:12+01:00",
        "Montag 2026-12-21",
        "Dienstag 2026-12-22",
        "Donnerstag 2026-12-31",
        "Freitag 2027-01-01",
        "Montag 2027-01-04",
        "Transkript:\nMorgen Zahnarzt",
    ] {
        assert!(prompt.contains(part), "{part} fehlt in:\n{prompt}");
    }
    assert!(!prompt.contains("2027-01-05"));
    // Ohne brauchbaren Zeitpunkt kein Kalender.
    assert!(!antwort::user_prompt("unbekannt", "auto", "x").contains("Montag"));
}

const API_ERROR: &[u8] = br#"{"error":{"type":"server_error","code":null}}"#;

#[test]
fn temporary_api_errors_only_delay_this_recording() {
    for status in [408, 409, 500, 502, 503] {
        assert!(
            matches!(antwort::check(status, API_ERROR), Err(Failure::Retry(_))),
            "{status}: {:?}",
            antwort::check(status, API_ERROR)
        );
    }
}

#[test]
fn api_errors_for_everyone_stop_and_broken_requests_are_skipped() {
    assert_eq!(antwort::check(200, b""), Ok(()));
    for status in [401, 403, 404, 429] {
        assert!(
            matches!(antwort::check(status, API_ERROR), Err(Failure::Stop(..))),
            "{status}"
        );
    }
    let quota = br#"{"error":{"type":"insufficient_quota","code":"insufficient_quota"}}"#;
    let model = br#"{"error":{"type":"invalid_request_error","code":"model_not_found"}}"#;
    for (status, body) in [(429, &quota[..]), (400, &model[..])] {
        let Err(Failure::Stop(_, wait)) = antwort::check(status, body) else {
            panic!("{status}");
        };
        assert_eq!(wait, Duration::from_secs(6 * 3600));
    }
    for status in [400, 413, 415, 422] {
        assert!(
            matches!(antwort::check(status, API_ERROR), Err(Failure::Skip(_))),
            "{status}"
        );
    }
}

#[test]
fn host_rejection_only_delays_this_recording() {
    assert_eq!(antwort::check_upload(201), Ok(()));
    for status in [400, 404, 411, 413, 422] {
        assert!(
            matches!(antwort::check_upload(status), Err(Failure::Retry(_))),
            "{status}: {:?}",
            antwort::check_upload(status)
        );
    }
    for status in [401, 500, 507] {
        assert!(
            matches!(antwort::check_upload(status), Err(Failure::Stop(..))),
            "{status}"
        );
    }
}

#[test]
fn waiting_time_doubles_up_to_a_day() {
    let mut retries = antwort::Retries::default();
    let now = Instant::now();
    let minutes: Vec<u64> = (0..8)
        .map(|_| retries.failed("a", now).as_secs() / 60)
        .collect();
    assert_eq!(minutes, [30, 60, 120, 240, 480, 960, 1440, 1440]);
    for _ in 0..100 {
        retries.failed("a", now); // kein Überlauf
    }
    retries.done("a");
    assert_eq!(retries.failed("a", now).as_secs() / 60, 30);
}

#[test]
fn failed_recording_does_not_block_newer_ones() {
    let list = || ["a", "b", "c"].map(str::to_owned).to_vec();
    let minutes = |m: u64| Duration::from_secs(m * 60);
    let mut retries = antwort::Retries::default();
    let start = Instant::now();
    assert_eq!(retries.due(list(), start), ["a", "b", "c"]);
    retries.failed("a", start);
    // Sofort danach ist die älteste nicht an der Reihe, sie wird nicht erneut gesendet.
    assert_eq!(retries.due(list(), start + minutes(15)), ["b", "c"]);
    // Nach der Wartezeit steht sie hinter denen ohne Fehler.
    assert_eq!(retries.due(list(), start + minutes(30)), ["b", "c", "a"]);
    // Zwei mit Fehler: die früher fällige zuerst.
    retries.failed("a", start + minutes(30)); // fällig nach 90 min
    retries.failed("b", start + minutes(40)); // fällig nach 70 min
    assert_eq!(retries.due(list(), start + minutes(90)), ["c", "b", "a"]);
}
