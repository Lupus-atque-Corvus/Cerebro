//! Transkription über die OpenAI-API (H2, Spezifikation 8).
//!
//! Nach jedem angenommenen WAV schickt der Host die Datei an
//! `POST <basis>/audio/transcriptions` und legt den Text als `<id>.txt` neben das WAV.
//! Ohne `OPENAI_API_KEY` bleibt die Transkription aus; der Empfang läuft trotzdem.

use std::path::Path;

/// Einstellungen der Transkription.
#[derive(Clone, Debug)]
pub struct SttConfig {
    /// API-Schlüssel (nur aus der Umgebung, nie im Repository).
    pub api_key: String,
    /// Basis-URL der API, Standard `https://api.openai.com/v1`.
    pub base_url: String,
    /// Modell, Standard `gpt-4o-mini-transcribe`.
    pub model: String,
    /// Sprachmodell für Einordnung (H3), Standard `gpt-4o-mini`.
    pub chat_model: String,
    /// Modell der Sprachausgabe (H4, H5), Standard `gpt-4o-mini-tts`.
    pub tts_model: String,
    /// Stimme der Sprachausgabe, Standard `alloy`.
    pub voice: String,
}

impl SttConfig {
    /// Liest `OPENAI_API_KEY`, `OPENAI_BASE_URL` und `CEREBRO_STT_MODEL`; `None` ohne Schlüssel.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        let api_key = std::env::var("OPENAI_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())?;
        Some(Self {
            api_key,
            base_url: std::env::var("OPENAI_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".to_owned()),
            model: std::env::var("CEREBRO_STT_MODEL")
                .unwrap_or_else(|_| "gpt-4o-mini-transcribe".to_owned()),
            chat_model: std::env::var("CEREBRO_CHAT_MODEL")
                .unwrap_or_else(|_| "gpt-4o-mini".to_owned()),
            tts_model: std::env::var("CEREBRO_TTS_MODEL")
                .unwrap_or_else(|_| "gpt-4o-mini-tts".to_owned()),
            voice: std::env::var("CEREBRO_TTS_VOICE").unwrap_or_else(|_| "alloy".to_owned()),
        })
    }
}

/// Schickt das WAV zur Transkription und liefert den Text.
///
/// # Errors
///
/// Netzfehler oder eine Antwort der API, die kein Erfolg ist (mit Statuscode und Text).
pub async fn transcribe(
    client: &reqwest::Client,
    config: &SttConfig,
    file_name: &str,
    wav: Vec<u8>,
) -> Result<String, String> {
    let part = reqwest::multipart::Part::bytes(wav)
        .file_name(file_name.to_owned())
        .mime_str("audio/wav")
        .map_err(|e| e.to_string())?;
    let form = reqwest::multipart::Form::new()
        .text("model", config.model.clone())
        .text("response_format", "text")
        .part("file", part);
    let response = client
        .post(format!(
            "{}/audio/transcriptions",
            config.base_url.trim_end_matches('/')
        ))
        .bearer_auth(&config.api_key)
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("Anfrage gescheitert: {e}"))?;
    let status = response.status();
    let body = response.text().await.map_err(|e| e.to_string())?;
    if status.is_success() {
        Ok(body.trim().to_owned())
    } else {
        // Der Fehlertext der API kann lang sein; für das Log reicht der Anfang.
        Err(format!(
            "API antwortet {status}: {}",
            body.chars().take(300).collect::<String>()
        ))
    }
}

/// Transkribiert `<dir>/<id>.wav` und schreibt `<dir>/<id>.txt`. Fehler landen im Log.
pub async fn transcribe_and_store(
    client: reqwest::Client,
    config: SttConfig,
    dir: &Path,
    id: &str,
    wav: Vec<u8>,
) {
    match transcribe(&client, &config, &format!("{id}.wav"), wav).await {
        Ok(text) => {
            if let Err(err) = crate::store(dir, &format!("{id}.txt"), text.as_bytes()).await {
                eprintln!("Transkript {id} nicht gespeichert: {err}");
            } else {
                println!("Transkript {id}: {} Zeichen", text.chars().count());
                crate::classify::classify_and_store(&client, &config, dir, id, &text).await;
            }
        }
        Err(err) => eprintln!("Transkription {id} gescheitert: {err}"),
    }
}
