//! Prüft die Auswertung der OpenAI-Antworten aus der Firmware (`ki_antwort.rs`). Die Datei
//! wird eingebunden, weil die Firmware auf dem PC nicht testbar ist.

#![allow(missing_docs, clippy::unwrap_used)]

// Die Firmware nutzt nicht jede Funktion im Test, und umgekehrt.
#[allow(dead_code)]
#[path = "../../firmware/src/ki_antwort.rs"]
mod antwort;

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
        {\"art\":\"aufgabe\",\"text\":\"Milch kaufen\",\"faellig\":\"2026-12-21\"},\
        {\"art\":\"termin\",\"text\":\"Zahnarzt\",\"faellig\":\"2026-12-22T09:30\"}]}\n```";
    let list = antwort::entries(content).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["faellig"], "2026-12-21");
    assert_eq!(list[1]["faellig"], "2026-12-22T09:30");
}

#[test]
fn entries_are_sanitized() {
    let long = "x".repeat(1000);
    let content = json!({"eintraege": [
        {"art": "unbekannt", "text": "A", "faellig": "morgen"},
        {"art": "aufgabe", "text": "   "},
        {"art": "aufgabe"},
        {"art": "notiz", "text": long, "faellig": "2026-13-99x"},
        {"text": "ohne Art", "faellig": null},
        {"art": "termin", "text": "Uhr", "faellig": "2026-12-22T25:00"},
        {"art": "termin", "text": "Monat", "faellig": "2026-13-01"},
    ]})
    .to_string();
    let list = antwort::entries(&content).unwrap();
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
    assert!(antwort::entries("Ich kann das nicht.").is_none());
    assert!(antwort::entries(r#"{"andere":1}"#).is_none());
    let many: Vec<_> = (0..50)
        .map(|i| json!({"art":"notiz","text":format!("n{i}")}))
        .collect();
    let content = json!({"eintraege": many}).to_string();
    assert_eq!(antwort::entries(&content).unwrap().len(), 20);
    // Leere Liste ist gültig: Aufnahme ohne Inhalt.
    assert_eq!(antwort::entries(r#"{"eintraege":[]}"#).unwrap().len(), 0);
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
            "2026-12-11T19:30:12+01:00".into()
        )
    );
    assert_eq!(antwort::meta("kaputt").0, "notiz");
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
    let list = antwort::entries(r#"{"eintraege":[{"art":"aufgabe","text":"Milch"}]}"#).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&antwort::einordnung_json("auto", list)).unwrap();
    assert_eq!(v["plugin"], "auto");
    assert_eq!(v["eintraege"][0]["text"], "Milch");
}
