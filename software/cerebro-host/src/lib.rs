//! Empfang und Ablage der Aufnahmen vom Gerät (H1, Spezifikation 7 und 8).
//!
//! Das Gerät lädt je Aufnahme zwei Dateien hoch: erst die Metadaten
//! (`PUT /v1/recordings/<id>/meta`), dann den Ton (`PUT /v1/recordings/<id>/audio`).
//! Jede Anfrage trägt `Authorization: Bearer <token>`. Abgelegt wird wie auf der
//! Karte: `<daten>/aufnahmen/JJJJ-MM-TT/<id>.wav` und `<id>.json`. Wiederholte
//! Uploads derselben Aufnahme überschreiben sie (gleicher Inhalt, kein Duplikat),
//! damit ein abgebrochener Upload einfach neu gestartet werden kann.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;

pub mod answers;
pub mod classify;
pub mod speech;
pub mod transcribe;
pub mod web;
use axum::body::{Body, to_bytes};
use axum::extract::{Path as UrlPath, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use transcribe::SttConfig;

/// Größte erlaubte Audiodatei (rund 4,4 Stunden bei 16 kHz, 16 Bit, mono).
pub const MAX_AUDIO_BYTES: usize = 512 * 1024 * 1024;
/// Größte erlaubte Metadaten-Datei.
pub const MAX_META_BYTES: usize = 64 * 1024;
/// Länge des WAV-Kopfs der Firmware.
const WAV_HEADER_LEN: usize = 44;

/// Einstellungen des Servers.
#[derive(Clone, Debug)]
pub struct Config {
    /// Wurzel der Ablage.
    pub data_dir: PathBuf,
    /// Erwartetes Token der Anfragen.
    pub token: String,
    /// Transkription über die OpenAI-API; `None` schaltet sie ab.
    pub stt: Option<SttConfig>,
}

/// Baut den Router. Ein leeres Token wird abgelehnt, damit nie ungeschützt gelauscht wird.
///
/// # Errors
///
/// Wenn das Token leer ist.
pub fn app(config: Config) -> Result<Router, &'static str> {
    if config.token.is_empty() {
        return Err("Token fehlt");
    }
    let state = Arc::new(config);
    Ok(Router::new()
        .route("/v1/recordings/{id}/meta", put(put_meta))
        .route("/v1/recordings", get(web::list))
        .route("/v1/recordings/{id}/audio", put(put_audio).get(web::audio))
        .route("/v1/manifest", get(get_manifest))
        .route("/v1/questions", post(answers::question))
        .route("/v1/briefings/{kind}", post(answers::briefing))
        .route("/v1/files/briefings/{name}", get(answers::briefing_file))
        .layer(middleware::from_fn_with_state(Arc::clone(&state), auth))
        // Nach der Schicht angehängt: die Seite selbst braucht kein Token.
        .route("/", get(web::index))
        .with_state(state))
}

/// Vergleich ohne Abbruch beim ersten Unterschied.
fn tokens_equal(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn auth(State(config): State<Arc<Config>>, request: Request, next: Next) -> Response {
    let ok = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|t| tokens_equal(t.as_bytes(), config.token.as_bytes()));
    if ok {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

/// Kennung wie `20261211-193012-a1b2`; liefert das Datum `JJJJ-MM-TT` für den Ordner.
/// Nur diese feste Form ist erlaubt, damit kein Pfad aus der Anfrage entkommt.
#[must_use]
pub fn day_of_id(id: &str) -> Option<String> {
    let b = id.as_bytes();
    let shape_ok = b.len() == 20
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && b[15] == b'-'
        && b[16..]
            .iter()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c));
    if !shape_ok {
        return None;
    }
    let (year, month, day) = (&id[..4], &id[4..6], &id[6..8]);
    let (m, d): (u32, u32) = (month.parse().ok()?, day.parse().ok()?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| format!("{year}-{month}-{day}"))
}

/// Prüft den WAV-Kopf: 16 kHz, 16 Bit, mono, Längenfelder passen zur Dateigröße.
///
/// # Errors
///
/// Beschreibt, was nicht stimmt.
pub fn check_wav(data: &[u8]) -> Result<(), &'static str> {
    if data.len() < WAV_HEADER_LEN {
        return Err("WAV zu kurz");
    }
    let u16_at = |i: usize| u16::from_le_bytes([data[i], data[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
    if &data[..4] != b"RIFF" || &data[8..12] != b"WAVE" || &data[12..16] != b"fmt " {
        return Err("kein WAV");
    }
    if u16_at(20) != 1 || u16_at(22) != 1 || u32_at(24) != 16_000 || u16_at(34) != 16 {
        return Err("Format ist nicht 16 kHz, 16 Bit, mono");
    }
    if &data[36..40] != b"data" {
        return Err("Datenblock fehlt");
    }
    let declared = u32_at(40) as usize;
    if declared + WAV_HEADER_LEN != data.len() || u32_at(4) as usize + 8 != data.len() {
        return Err("Länge im Kopf passt nicht zur Datei");
    }
    Ok(())
}

fn authorized_dir(config: &Config, id: &str) -> Result<PathBuf, StatusCode> {
    let day = day_of_id(id).ok_or(StatusCode::BAD_REQUEST)?;
    Ok(config.data_dir.join("aufnahmen").join(day))
}

/// Schreibt erst in eine Teildatei und benennt sie dann um; so liegt nie eine halbe Datei unter dem Endnamen.
pub(crate) async fn store(dir: &Path, name: &str, data: &[u8]) -> std::io::Result<()> {
    tokio::fs::create_dir_all(dir).await?;
    let part = dir.join(format!("{name}.part"));
    tokio::fs::write(&part, data).await?;
    tokio::fs::rename(&part, dir.join(name)).await
}

async fn put_meta(
    State(config): State<Arc<Config>>,
    UrlPath(id): UrlPath<String>,
    body: Body,
) -> Response {
    let dir = match authorized_dir(&config, &id) {
        Ok(dir) => dir,
        Err(code) => return code.into_response(),
    };
    let Ok(data) = to_bytes(body, MAX_META_BYTES).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    // Die Metadaten müssen zur Kennung passen, sonst landet eine Datei unter falscher ID.
    let expected = format!("\"id\": \"{id}\"");
    if !String::from_utf8_lossy(&data).contains(&expected) {
        return (StatusCode::UNPROCESSABLE_ENTITY, "id passt nicht").into_response();
    }
    match store(&dir, &format!("{id}.json"), &data).await {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(_) => StatusCode::INSUFFICIENT_STORAGE.into_response(),
    }
}

async fn put_audio(
    State(config): State<Arc<Config>>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let dir = match authorized_dir(&config, &id) {
        Ok(dir) => dir,
        Err(code) => return code.into_response(),
    };
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    if declared.is_none_or(|n| n > MAX_AUDIO_BYTES) {
        return StatusCode::LENGTH_REQUIRED.into_response();
    }
    let Ok(data) = to_bytes(body, MAX_AUDIO_BYTES).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    if let Err(reason) = check_wav(&data) {
        return (StatusCode::UNPROCESSABLE_ENTITY, reason).into_response();
    }
    match store(&dir, &format!("{id}.wav"), &data).await {
        Ok(()) => {
            if let Some(stt) = config.stt.clone() {
                let (client, wav) = (reqwest::Client::new(), data.to_vec());
                let (dir, id) = (dir.clone(), id.clone());
                tokio::spawn(async move {
                    transcribe::transcribe_and_store(client, stt, &dir, &id, wav).await;
                });
            }
            (
                StatusCode::CREATED,
                format!("{{\"id\":\"{id}\",\"bytes\":{}}}", data.len()),
            )
                .into_response()
        }
        Err(_) => StatusCode::INSUFFICIENT_STORAGE.into_response(),
    }
}

/// Manifest ohne eigene Datei: nur das Standard-Plugin.
const DEFAULT_MANIFEST: &str = "{\"version\":1,\"standard\":\"auto\",\"plugins\":[{\"id\":\"auto\",\"name\":\"Automatisch\"}]}";

/// `GET /v1/manifest`: `<data_dir>/manifest.json`, ohne Datei das Standard-Manifest.
async fn get_manifest(State(config): State<Arc<Config>>) -> Response {
    let body = match tokio::fs::read_to_string(config.data_dir.join("manifest.json")).await {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => DEFAULT_MANIFEST.to_owned(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}

#[cfg(test)]
mod daten_tests;
#[cfg(test)]
mod ki_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wiederherstellung_tests;
