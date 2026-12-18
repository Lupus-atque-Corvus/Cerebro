//! H6: Web-Oberfläche auf dem PC (Spezifikation 8): Liste der Aufnahmen mit
//! Transkript und Einordnung, Suche, Anhören, Aufgabenliste.
//!
//! Die Seite selbst enthält keine Daten und ist ohne Token abrufbar; alle Daten
//! kommen über die Wege mit Token.

use std::sync::Arc;

use axum::extract::{Path as UrlPath, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use serde_json::{Value, json};

use crate::{Config, authorized_dir};

/// Höchstzahl der Aufnahmen in der Liste (neueste zuerst).
const MAX_LIST: usize = 500;

/// `GET /`: die Seite.
pub async fn index() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}

async fn read_json(path: std::path::PathBuf) -> Option<Value> {
    let text = tokio::fs::read_to_string(path).await.ok()?;
    serde_json::from_str(&text).ok()
}

/// `GET /v1/recordings`: neueste zuerst, mit Metadaten, Transkript und Einordnung.
pub async fn list(State(config): State<Arc<Config>>) -> Response {
    let root = config.data_dir.join("aufnahmen");
    let mut ids = Vec::new();
    if let Ok(mut days) = tokio::fs::read_dir(&root).await {
        while let Ok(Some(day)) = days.next_entry().await {
            let Ok(mut files) = tokio::fs::read_dir(day.path()).await else {
                continue;
            };
            while let Ok(Some(file)) = files.next_entry().await {
                let name = file.file_name().to_string_lossy().into_owned();
                // Kennung aus <id>.json oder <id>.wav; day_of_id prüft die Form.
                if let Some(id) = name
                    .strip_suffix(".json")
                    .or_else(|| name.strip_suffix(".wav"))
                    && crate::day_of_id(id).is_some()
                {
                    ids.push(id.to_owned());
                }
            }
        }
    }
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids.dedup();
    ids.truncate(MAX_LIST);
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let Ok(dir) = authorized_dir(&config, &id) else {
            continue;
        };
        out.push(json!({
            "id": id,
            "meta": read_json(dir.join(format!("{id}.json"))).await,
            "transcript": tokio::fs::read_to_string(dir.join(format!("{id}.txt"))).await.ok(),
            "einordnung": read_json(dir.join(format!("{id}.einordnung.json"))).await,
            "audio": tokio::fs::try_exists(dir.join(format!("{id}.wav"))).await.unwrap_or(false),
        }));
    }
    (
        [(header::CONTENT_TYPE, "application/json")],
        Value::Array(out).to_string(),
    )
        .into_response()
}

/// `GET /v1/recordings/{id}/audio`: das WAV.
pub async fn audio(State(config): State<Arc<Config>>, UrlPath(id): UrlPath<String>) -> Response {
    let dir = match authorized_dir(&config, &id) {
        Ok(dir) => dir,
        Err(code) => return code.into_response(),
    };
    match tokio::fs::read(dir.join(format!("{id}.wav"))).await {
        Ok(data) => ([(header::CONTENT_TYPE, "audio/wav")], data).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}
