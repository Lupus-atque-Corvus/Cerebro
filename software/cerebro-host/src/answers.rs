//! H4 Fragen an frühere Aufnahmen und H5 Briefings, beide gesprochen (Spezifikation 2.1, 7).
//!
//! - `POST /v1/questions`: Rumpf ist die Frage als WAV (16 kHz). Der Host
//!   transkribiert, sucht passende Notizen, lässt die KI antworten und schickt die
//!   Antwort als WAV zurück (`200`, `audio/wav`). Frage und Antwort stehen als Text
//!   in den Kopfzeilen `X-Cerebro-Frage` und `X-Cerebro-Antwort` (prozentkodiert).
//! - `POST /v1/briefings/{tag|woche}`: Briefing über den letzten Tag mit Aufnahmen
//!   bzw. die letzten sieben; legt `briefings/<art>-<datum>.txt` und `.wav` ab und
//!   antwortet mit JSON (Text und Dateipfad).
//! - `GET /v1/files/briefings/{name}`: Briefing-Datei für das Gerät.

use std::path::Path;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::Config;
use crate::classify::chat;
use crate::speech::speak;

/// Größte Frage (2 Minuten Ton).
const MAX_QUESTION_BYTES: usize = 44 + 2 * 16_000 * 120;
/// Höchstens so viel Notiztext geht als Kontext an die KI.
const MAX_CONTEXT_CHARS: usize = 24_000;

/// Eine Aufnahme mit Text, für den Kontext.
struct Note {
    id: String,
    day: String,
    text: String,
}

/// Alle Notizen mit Transkript, neueste zuerst; `days` begrenzt auf die jüngsten Tagesordner.
async fn notes(data_dir: &Path, days: Option<usize>) -> Vec<Note> {
    let mut day_dirs = Vec::new();
    if let Ok(mut rd) = tokio::fs::read_dir(data_dir.join("aufnahmen")).await {
        while let Ok(Some(e)) = rd.next_entry().await {
            day_dirs.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    day_dirs.sort_unstable_by(|a, b| b.cmp(a));
    if let Some(n) = days {
        day_dirs.truncate(n);
    }
    let mut out = Vec::new();
    for day in day_dirs {
        let dir = data_dir.join("aufnahmen").join(&day);
        let Ok(mut rd) = tokio::fs::read_dir(&dir).await else {
            continue;
        };
        let mut ids = Vec::new();
        while let Ok(Some(e)) = rd.next_entry().await {
            if let Some(id) = e.file_name().to_string_lossy().strip_suffix(".txt") {
                ids.push(id.to_owned());
            }
        }
        ids.sort_unstable_by(|a, b| b.cmp(a));
        for id in ids {
            let text = tokio::fs::read_to_string(dir.join(format!("{id}.txt")))
                .await
                .unwrap_or_default();
            let tags = tokio::fs::read_to_string(dir.join(format!("{id}.einordnung.json")))
                .await
                .unwrap_or_default();
            out.push(Note {
                id,
                day: day.clone(),
                text: if tags.is_empty() {
                    text
                } else {
                    format!("{text}\nEinordnung: {tags}")
                },
            });
        }
    }
    out
}

/// Wörter der Frage mit mehr als drei Buchstaben, klein geschrieben.
fn keywords(question: &str) -> Vec<String> {
    question
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 3)
        .map(str::to_lowercase)
        .collect()
}

/// Wählt Notizen für die Frage: zuerst die mit den meisten Suchwörtern, dann die jüngsten.
fn pick_context(notes: Vec<Note>, question: &str) -> String {
    let words = keywords(question);
    let mut scored: Vec<(usize, usize, Note)> = notes
        .into_iter()
        .enumerate()
        .map(|(age, n)| {
            let lower = n.text.to_lowercase();
            (
                words.iter().filter(|w| lower.contains(w.as_str())).count(),
                age,
                n,
            )
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut context = String::new();
    for (_, _, n) in scored {
        let entry = format!("[{} {}]\n{}\n\n", n.day, n.id, n.text);
        if context.len() + entry.len() > MAX_CONTEXT_CHARS {
            break;
        }
        context.push_str(&entry);
    }
    context
}

/// Text für eine Kopfzeile: alles außer sicheren Zeichen prozentkodiert.
fn header_text(text: &str) -> HeaderValue {
    let mut out = String::new();
    for b in text.bytes().take(2000) {
        if b.is_ascii_alphanumeric() || b" .,-_?!".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    HeaderValue::from_str(&out).unwrap_or_else(|_| HeaderValue::from_static(""))
}

/// `POST /v1/questions`.
pub async fn question(State(config): State<Arc<Config>>, body: Body) -> Response {
    let Some(ai) = config.stt.clone() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "OPENAI_API_KEY fehlt").into_response();
    };
    let Ok(data) = to_bytes(body, MAX_QUESTION_BYTES).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    if let Err(reason) = crate::check_wav(&data) {
        return (StatusCode::UNPROCESSABLE_ENTITY, reason).into_response();
    }
    let client = reqwest::Client::new();
    let result = async {
        let question = crate::transcribe::transcribe(&client, &ai, "frage.wav", data.to_vec()).await?;
        let context = pick_context(notes(&config.data_dir, None).await, &question);
        let system = "Du beantwortest Fragen zu den gesprochenen Notizen des Nutzers. Antworte kurz, \
            in zwei bis vier gesprochenen Sätzen, in der Sprache der Frage, ohne Aufzählungszeichen. \
            Steht die Antwort nicht in den Notizen, sag das ehrlich.";
        let answer = chat(&client, &ai, system, &format!("Notizen:\n{context}\nFrage: {question}"), false).await?;
        let audio = speak(&client, &ai, &answer).await?;
        Ok::<_, String>((question, answer, audio))
    }
    .await;
    match result {
        Ok((question, answer, audio)) => {
            println!(
                "Frage beantwortet: {} Zeichen Antwort",
                answer.chars().count()
            );
            let mut response = ([(header::CONTENT_TYPE, "audio/wav")], audio).into_response();
            response
                .headers_mut()
                .insert("x-cerebro-frage", header_text(&question));
            response
                .headers_mut()
                .insert("x-cerebro-antwort", header_text(&answer));
            response
        }
        Err(err) => {
            eprintln!("Frage gescheitert: {err}");
            (StatusCode::BAD_GATEWAY, err).into_response()
        }
    }
}

/// `POST /v1/briefings/{art}` mit `art` = `tag` oder `woche`.
pub async fn briefing(
    State(config): State<Arc<Config>>,
    UrlPath(kind): UrlPath<String>,
) -> Response {
    let Some(ai) = config.stt.clone() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "OPENAI_API_KEY fehlt").into_response();
    };
    let (days, what) = match kind.as_str() {
        "tag" => (1, "Tagesbriefing"),
        "woche" => (7, "Wochenbriefing"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let notes = notes(&config.data_dir, Some(days)).await;
    let Some(date) = notes.first().map(|n| n.day.clone()) else {
        return (StatusCode::NOT_FOUND, "keine Aufnahmen mit Transkript").into_response();
    };
    let context = pick_context(notes, "");
    let client = reqwest::Client::new();
    let system = format!(
        "Erstelle ein gesprochenes {what} aus den Notizen des Nutzers: zuerst offene Aufgaben und \
         anstehende Termine, dann das Wichtigste aus den übrigen Notizen. Höchstens 150 Wörter, \
         ganze Sätze ohne Aufzählungszeichen, auf Deutsch."
    );
    let result = async {
        let text = chat(&client, &ai, &system, &context, false).await?;
        let audio = speak(&client, &ai, &text).await?;
        Ok::<_, String>((text, audio))
    }
    .await;
    let (text, audio) = match result {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{what} gescheitert: {err}");
            return (StatusCode::BAD_GATEWAY, err).into_response();
        }
    };
    let dir = config.data_dir.join("briefings");
    let name = format!("{kind}-{date}");
    let stored = async {
        crate::store(&dir, &format!("{name}.txt"), text.as_bytes()).await?;
        crate::store(&dir, &format!("{name}.wav"), &audio).await
    }
    .await;
    if stored.is_err() {
        return StatusCode::INSUFFICIENT_STORAGE.into_response();
    }
    println!("{what} {date} erzeugt");
    let body = json!({"text": text, "audio": format!("briefings/{name}.wav")});
    (
        [(header::CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
        .into_response()
}

/// `GET /v1/files/briefings/{name}`: nur Dateinamen ohne Pfadanteile.
pub async fn briefing_file(
    State(config): State<Arc<Config>>,
    UrlPath(name): UrlPath<String>,
) -> Response {
    let safe = !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
        && !name.starts_with('.')
        && (name.ends_with(".wav") || name.ends_with(".txt"));
    if !safe {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let kind = if name.ends_with(".wav") {
        "audio/wav"
    } else {
        "text/plain; charset=utf-8"
    };
    match tokio::fs::read(config.data_dir.join("briefings").join(&name)).await {
        Ok(data) => ([(header::CONTENT_TYPE, kind)], data).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: &str, text: &str) -> Note {
        Note {
            id: id.into(),
            day: "2026-12-11".into(),
            text: text.into(),
        }
    }

    #[test]
    fn context_prefers_matching_notes() {
        let notes = vec![
            note("neu", "Wetter war schön"),
            note("alt", "Zahnarzt am Dienstag um neun"),
        ];
        let ctx = pick_context(notes, "Wann ist der Zahnarzt?");
        assert!(ctx.find("Zahnarzt").unwrap() < ctx.find("Wetter").unwrap());
    }

    #[test]
    fn header_text_is_ascii() {
        let v = header_text("Grüße, Welt?\n");
        assert_eq!(v.to_str().unwrap(), "Gr%C3%BC%C3%9Fe, Welt?%0A");
    }
}
