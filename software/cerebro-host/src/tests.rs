//! Tests gegen einen echten Server auf einem freien Port, mit rohen HTTP-Anfragen.

use std::path::PathBuf;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::transcribe::SttConfig;
use super::{Config, app, check_wav, day_of_id};

const TOKEN: &str = "geheim-fuer-den-test";
const ID: &str = "20261211-193012-a1b2";

fn wav(samples: usize) -> Vec<u8> {
    let data_len = u32::try_from(samples * 2).unwrap();
    let mut v = Vec::new();
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(data_len + 36).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&16_000u32.to_le_bytes());
    v.extend_from_slice(&32_000u32.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    v.extend(std::iter::repeat_n(7u8, samples * 2));
    v
}

fn meta(id: &str) -> Vec<u8> {
    format!("{{\n  \"id\": \"{id}\",\n  \"art\": \"notiz\"\n}}\n").into_bytes()
}

struct Server {
    addr: std::net::SocketAddr,
    dir: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn start(name: &str) -> Server {
    start_with(name, None).await
}

async fn start_with(name: &str, stt: Option<SttConfig>) -> Server {
    let dir = std::env::temp_dir().join(format!("cerebro-host-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let router = app(Config {
        data_dir: dir.clone(),
        token: TOKEN.to_owned(),
        stt,
    })
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    Server { addr, dir }
}

/// Schickt eine Anfrage und liefert Statuscode und Rumpf.
async fn send(
    server: &Server,
    path: &str,
    token: Option<&str>,
    body: &[u8],
    content_length: bool,
) -> (u16, String) {
    let mut stream = TcpStream::connect(server.addr).await.unwrap();
    // Leerer Rumpf heißt hier GET (Manifest, Liste, Seite).
    let method = if body.is_empty() { "GET" } else { "PUT" };
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n");
    if let Some(t) = token {
        head.push_str(&format!("Authorization: Bearer {t}\r\n"));
    }
    if content_length {
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    } else {
        head.push_str("Transfer-Encoding: chunked\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    if content_length {
        stream.write_all(body).await.unwrap();
    } else {
        stream
            .write_all(format!("{:x}\r\n", body.len()).as_bytes())
            .await
            .unwrap();
        stream.write_all(body).await.unwrap();
        stream.write_all(b"\r\n0\r\n\r\n").await.unwrap();
    }
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.unwrap();
    let text = String::from_utf8_lossy(&raw).into_owned();
    let status = text.split_whitespace().nth(1).unwrap().parse().unwrap();
    let rest = text.split("\r\n\r\n").nth(1).unwrap_or("").to_owned();
    (status, rest)
}

fn stored(server: &Server, name: &str) -> PathBuf {
    server.dir.join("aufnahmen/2026-12-11").join(name)
}

#[tokio::test]
async fn rejects_missing_and_wrong_token() {
    let s = start("auth").await;
    let path = format!("/v1/recordings/{ID}/meta");
    assert_eq!(send(&s, &path, None, &meta(ID), true).await.0, 401);
    assert_eq!(
        send(&s, &path, Some("falsch"), &meta(ID), true).await.0,
        401
    );
    assert!(!s.dir.exists());
}

#[tokio::test]
async fn stores_meta_and_audio_under_the_day_folder() {
    let s = start("store").await;
    let audio = wav(1600);
    let m = meta(ID);
    assert_eq!(
        send(
            &s,
            &format!("/v1/recordings/{ID}/meta"),
            Some(TOKEN),
            &m,
            true
        )
        .await
        .0,
        201
    );
    let (code, body) = send(
        &s,
        &format!("/v1/recordings/{ID}/audio"),
        Some(TOKEN),
        &audio,
        true,
    )
    .await;
    assert_eq!(code, 201);
    assert!(body.contains(ID) && body.contains(&audio.len().to_string()));
    assert_eq!(std::fs::read(stored(&s, &format!("{ID}.json"))).unwrap(), m);
    assert_eq!(
        std::fs::read(stored(&s, &format!("{ID}.wav"))).unwrap(),
        audio
    );
    // Keine Teildateien übrig.
    let left: Vec<_> = std::fs::read_dir(stored(&s, "").parent().unwrap().join("2026-12-11"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert!(left.iter().all(|n| !n.ends_with(".part")), "{left:?}");
}

#[tokio::test]
async fn repeated_upload_replaces_without_duplicate() {
    let s = start("repeat").await;
    let path = format!("/v1/recordings/{ID}/audio");
    assert_eq!(send(&s, &path, Some(TOKEN), &wav(100), true).await.0, 201);
    let second = wav(200);
    assert_eq!(send(&s, &path, Some(TOKEN), &second, true).await.0, 201);
    assert_eq!(
        std::fs::read(stored(&s, &format!("{ID}.wav"))).unwrap(),
        second
    );
}

#[tokio::test]
async fn rejects_bad_ids() {
    let s = start("ids").await;
    for id in [
        "abc",
        "20261311-193012-a1b2",
        "20261211-193012-zzzz",
        "..%2F..%2Fx",
    ] {
        let (code, _) = send(
            &s,
            &format!("/v1/recordings/{id}/meta"),
            Some(TOKEN),
            &meta(id),
            true,
        )
        .await;
        assert!(code == 400 || code == 404, "{id}: {code}");
    }
    assert!(!s.dir.join("aufnahmen").exists());
}

#[tokio::test]
async fn rejects_broken_audio_and_mismatched_meta() {
    let s = start("bad").await;
    let path = format!("/v1/recordings/{ID}/audio");
    let mut short_header = wav(100);
    short_header[40..44].copy_from_slice(&10u32.to_le_bytes());
    for body in [b"kein wav".to_vec(), short_header, wav(100)[..60].to_vec()] {
        assert_eq!(send(&s, &path, Some(TOKEN), &body, true).await.0, 422);
    }
    let mut wrong_rate = wav(100);
    wrong_rate[24..28].copy_from_slice(&44_100u32.to_le_bytes());
    assert_eq!(send(&s, &path, Some(TOKEN), &wrong_rate, true).await.0, 422);
    assert_eq!(
        send(
            &s,
            &format!("/v1/recordings/{ID}/meta"),
            Some(TOKEN),
            &meta("20261211-193012-ffff"),
            true
        )
        .await
        .0,
        422
    );
    assert!(!s.dir.join("aufnahmen").exists());
}

#[tokio::test]
async fn audio_needs_content_length() {
    let s = start("chunked").await;
    let path = format!("/v1/recordings/{ID}/audio");
    assert_eq!(send(&s, &path, Some(TOKEN), &wav(100), false).await.0, 411);
}

#[test]
fn empty_token_is_refused() {
    let config = Config {
        data_dir: PathBuf::from("x"),
        token: String::new(),
        stt: None,
    };
    assert!(app(config).is_err());
}

#[test]
fn ids_map_to_day_folders() {
    assert_eq!(
        day_of_id("20261211-193012-a1b2").as_deref(),
        Some("2026-12-11")
    );
    assert_eq!(day_of_id("20261211-193012-A1B2"), None);
    assert_eq!(day_of_id("20261211-193012-a1b"), None);
    assert_eq!(day_of_id("20260011-193012-a1b2"), None);
    assert_eq!(day_of_id("../../etc/passwd-aaaaaa"), None);
}

#[test]
fn wav_check_accepts_firmware_header() {
    assert!(check_wav(&wav(16_000)).is_ok());
    assert!(check_wav(&wav(0)).is_ok());
}

/// Nachgebauter Transkriptions-Endpunkt: prüft Schlüssel, Modell und Datei.
async fn fake_openai() -> std::net::SocketAddr {
    use axum::http::HeaderMap;
    async fn handler(
        headers: HeaderMap,
        body: axum::body::Bytes,
    ) -> (axum::http::StatusCode, String) {
        let auth = headers.get("authorization").and_then(|v| v.to_str().ok());
        let body = String::from_utf8_lossy(&body);
        if auth != Some("Bearer sk-test") {
            return (
                axum::http::StatusCode::UNAUTHORIZED,
                "falscher Schluessel".into(),
            );
        }
        let ok = body.contains("gpt-4o-mini-transcribe")
            && (body.contains("filename=\"20261211-193012-a1b2.wav\"")
                || body.contains("filename=\"frage.wav\""))
            && body.contains("RIFF");
        if ok {
            (axum::http::StatusCode::OK, "Milch kaufen.\n".into())
        } else {
            (axum::http::StatusCode::BAD_REQUEST, "unerwartet".into())
        }
    }
    /// Einordnung: erwartet Transkript und Startzeit, antwortet mit einem Eintrag.
    async fn chat(headers: HeaderMap, body: String) -> (axum::http::StatusCode, String) {
        let auth = headers.get("authorization").and_then(|v| v.to_str().ok());
        if auth != Some("Bearer sk-test") || !body.contains("Milch kaufen.") {
            return (axum::http::StatusCode::BAD_REQUEST, "unerwartet".into());
        }
        // Einordnung verlangt JSON und braucht den Aufnahmezeitpunkt; Fragen und Briefings nicht.
        let content = if body.contains("json_object") {
            if !body.contains("2026-12-11T19:30:12") {
                return (
                    axum::http::StatusCode::BAD_REQUEST,
                    "Zeitpunkt fehlt".into(),
                );
            }
            r#"{"eintraege":[{"art":"aufgabe","text":"Milch kaufen","faellig":null}]}"#
        } else {
            "Du wolltest Milch kaufen."
        };
        (
            axum::http::StatusCode::OK,
            serde_json::json!({"choices":[{"message":{"content":content}}]}).to_string(),
        )
    }
    let router = axum::Router::new()
        .route("/v1/audio/transcriptions", axum::routing::post(handler))
        .route("/v1/chat/completions", axum::routing::post(chat))
        .route(
            "/v1/audio/speech",
            axum::routing::post(|body: String| async move {
                // 0,1 s Stille bei 24 kHz, wenn Text und Format stimmen.
                if body.contains("Milch") && body.contains("\"pcm\"") {
                    (axum::http::StatusCode::OK, vec![0u8; 4800])
                } else {
                    (axum::http::StatusCode::BAD_REQUEST, Vec::new())
                }
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    addr
}

#[tokio::test]
async fn audio_upload_writes_transcript() {
    let api = fake_openai().await;
    let s = start_with(
        "stt",
        Some(SttConfig {
            api_key: "sk-test".into(),
            base_url: format!("http://{api}/v1"),
            model: "gpt-4o-mini-transcribe".into(),
            chat_model: "gpt-4o-mini".into(),
            tts_model: "gpt-4o-mini-tts".into(),
            voice: "alloy".into(),
        }),
    )
    .await;
    let meta_body = format!(
        "{{\"id\": \"{ID}\", \"start\": \"2026-12-11T19:30:12+01:00\", \"plugin\": \"auto\"}}"
    );
    assert_eq!(
        send(
            &s,
            &format!("/v1/recordings/{ID}/meta"),
            Some(TOKEN),
            meta_body.as_bytes(),
            true
        )
        .await
        .0,
        201
    );
    let path = format!("/v1/recordings/{ID}/audio");
    assert_eq!(send(&s, &path, Some(TOKEN), &wav(1600), true).await.0, 201);
    let txt = stored(&s, &format!("{ID}.einordnung.json"));
    for _ in 0..50 {
        if txt.exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let result: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&txt).unwrap()).unwrap();
    assert_eq!(result["eintraege"][0]["art"], "aufgabe");
    assert_eq!(result["plugin"], "auto");
    assert_eq!(
        std::fs::read_to_string(stored(&s, &format!("{ID}.txt"))).unwrap(),
        "Milch kaufen."
    );
}

#[tokio::test]
async fn transcribe_reports_api_errors() {
    let api = fake_openai().await;
    let config = SttConfig {
        api_key: "sk-falsch".into(),
        base_url: format!("http://{api}/v1"),
        model: "gpt-4o-mini-transcribe".into(),
        chat_model: "gpt-4o-mini".into(),
        tts_model: "gpt-4o-mini-tts".into(),
        voice: "alloy".into(),
    };
    let err = super::transcribe::transcribe(&reqwest::Client::new(), &config, "x.wav", wav(10))
        .await
        .unwrap_err();
    assert!(err.contains("401"), "{err}");
}

/// Prüft TLS gegen die echte API ohne Schlüssel (erwartet 401). Braucht Netz:
/// `cargo test -p cerebro-host -- --ignored`.
#[tokio::test]
#[ignore = "braucht Netz"]
async fn real_api_answers_over_tls() {
    let config = SttConfig {
        api_key: "ungueltig".into(),
        base_url: "https://api.openai.com/v1".into(),
        model: "gpt-4o-mini-transcribe".into(),
        chat_model: "gpt-4o-mini".into(),
        tts_model: "gpt-4o-mini-tts".into(),
        voice: "alloy".into(),
    };
    let err = super::transcribe::transcribe(&reqwest::Client::new(), &config, "x.wav", wav(10))
        .await
        .unwrap_err();
    assert!(err.contains("401"), "{err}");
}

#[tokio::test]
async fn manifest_defaults_and_serves_file() {
    let s = start("manifest").await;
    assert_eq!(send(&s, "/v1/manifest", None, b"", true).await.0, 401);
    let (code, body) = send(&s, "/v1/manifest", Some(TOKEN), b"", true).await;
    assert_eq!(code, 200);
    let m = cerebro_core::manifest::Manifest::parse(&body).unwrap();
    assert_eq!(m.plugins()[m.default_index()].id, "auto");
    std::fs::create_dir_all(&s.dir).unwrap();
    std::fs::write(
        s.dir.join("manifest.json"),
        r#"{"version":2,"plugins":[{"id":"e","name":"Einkauf"}]}"#,
    )
    .unwrap();
    let (_, body) = send(&s, "/v1/manifest", Some(TOKEN), b"", true).await;
    assert!(body.contains("Einkauf"), "{body}");
}

#[tokio::test]
async fn web_page_is_public_and_list_needs_token() {
    let s = start("web").await;
    let (code, page) = send(&s, "/", None, b"", true).await;
    assert_eq!(code, 200);
    assert!(page.contains("<title>Cerebro</title>"));
    assert_eq!(send(&s, "/v1/recordings", None, b"", true).await.0, 401);
    let (code, body) = send(&s, "/v1/recordings", Some(TOKEN), b"", true).await;
    assert_eq!((code, body.as_str()), (200, "[]"));
    // Aufnahme anlegen, dann erscheint sie mit Metadaten und Ton.
    let audio = wav(160);
    send(
        &s,
        &format!("/v1/recordings/{ID}/meta"),
        Some(TOKEN),
        &meta(ID),
        true,
    )
    .await;
    send(
        &s,
        &format!("/v1/recordings/{ID}/audio"),
        Some(TOKEN),
        &audio,
        true,
    )
    .await;
    let (_, body) = send(&s, "/v1/recordings", Some(TOKEN), b"", true).await;
    let list: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(list[0]["id"], ID);
    assert_eq!(list[0]["meta"]["art"], "notiz");
    assert_eq!(list[0]["audio"], true);
    assert!(list[0]["transcript"].is_null());
    assert_eq!(
        send(&s, &format!("/v1/recordings/{ID}/audio"), None, b"", true)
            .await
            .0,
        401
    );
    let (code, _) = send(
        &s,
        &format!("/v1/recordings/{ID}/audio"),
        Some(TOKEN),
        b"",
        true,
    )
    .await;
    assert_eq!(code, 200);
}

/// Host mit nachgebauter API und einer Aufnahme samt Transkript.
async fn start_with_note(name: &str) -> Server {
    let api = fake_openai().await;
    let s = start_with(
        name,
        Some(SttConfig {
            api_key: "sk-test".into(),
            base_url: format!("http://{api}/v1"),
            model: "gpt-4o-mini-transcribe".into(),
            chat_model: "gpt-4o-mini".into(),
            tts_model: "gpt-4o-mini-tts".into(),
            voice: "alloy".into(),
        }),
    )
    .await;
    std::fs::create_dir_all(stored(&s, "").parent().unwrap().join("2026-12-11")).unwrap();
    std::fs::write(stored(&s, &format!("{ID}.txt")), "Milch kaufen.").unwrap();
    s
}

/// POST mit Rumpf; liefert Status, Kopf und Rumpf als Bytes.
async fn post(server: &Server, path: &str, body: &[u8]) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(server.addr).await.unwrap();
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\nAuthorization: Bearer {TOKEN}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.unwrap();
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let head = String::from_utf8_lossy(&raw[..split]).into_owned();
    let status = head.split_whitespace().nth(1).unwrap().parse().unwrap();
    (status, head, raw[split + 4..].to_vec())
}

#[tokio::test]
async fn question_is_answered_with_speech() {
    let s = start_with_note("frage").await;
    let (code, head, body) = post(&s, "/v1/questions", &wav(1600)).await;
    assert_eq!(code, 200, "{head}");
    assert!(
        head.to_lowercase()
            .contains("x-cerebro-antwort: du wolltest milch kaufen."),
        "{head}"
    );
    // 2400 Proben bei 24 kHz werden 1600 bei 16 kHz.
    assert!(super::check_wav(&body).is_ok());
    assert_eq!(body.len(), 44 + 1600 * 2);
    assert_eq!(post(&s, "/v1/questions", b"kein wav").await.0, 422);
}

#[tokio::test]
async fn briefing_is_stored_and_served() {
    let s = start_with_note("briefing").await;
    let (code, _, body) = post(&s, "/v1/briefings/tag", b"").await;
    assert_eq!(code, 200);
    let answer: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(answer["audio"], "briefings/tag-2026-12-11.wav");
    assert_eq!(answer["text"], "Du wolltest Milch kaufen.");
    let (code, wav_body) = send(
        &s,
        "/v1/files/briefings/tag-2026-12-11.wav",
        Some(TOKEN),
        b"",
        true,
    )
    .await;
    assert_eq!(code, 200);
    assert!(!wav_body.is_empty());
    assert_eq!(
        send(&s, "/v1/files/briefings/..%2Fx.wav", Some(TOKEN), b"", true)
            .await
            .0,
        400
    );
    assert_eq!(post(&s, "/v1/briefings/jahr", b"").await.0, 404);
}
