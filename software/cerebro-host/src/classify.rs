//! H3: Einordnung des Transkripts über die OpenAI-API (Spezifikation 2.1, 2.2).
//!
//! Das Standard-Plugin „auto“ sortiert in Aufgabe, Termin, Erinnerung und Notiz.
//! Ein Plugin aus `<data_dir>/manifest.json` kann mit dem Feld `anweisung` eine
//! eigene Anweisung an die KI mitgeben (das Gerät überspringt das Feld). Ergebnis:
//! `<id>.einordnung.json` neben dem Transkript.

use std::path::Path;

use serde_json::{Value, json};

use crate::transcribe::SttConfig;

/// Anweisung für das Standard-Plugin.
const SYSTEM: &str = "Du ordnest gesprochene Notizen ein. Antworte nur mit JSON der Form \
{\"eintraege\":[{\"art\":\"aufgabe|termin|erinnerung|notiz\",\"text\":\"...\",\"faellig\":\"JJJJ-MM-TTTHH:MM oder null\"}]}. \
Eine Aufnahme kann mehrere Einträge enthalten. Relative Angaben wie „morgen“ beziehen sich auf den Aufnahmezeitpunkt. \
Schreibe die Texte kurz, in der Sprache der Aufnahme.";

/// Plugin-ID aus dem Metadaten-JSON, sonst „auto“.
fn plugin_of(meta: &Value) -> &str {
    meta.get("plugin").and_then(Value::as_str).unwrap_or("auto")
}

/// Anweisung des Plugins aus dem Manifest, falls vorhanden.
fn instruction(manifest: Option<&Value>, plugin: &str) -> Option<String> {
    manifest?
        .get("plugins")?
        .as_array()?
        .iter()
        .find(|p| p.get("id").and_then(Value::as_str) == Some(plugin))?
        .get("anweisung")?
        .as_str()
        .map(str::to_owned)
}

/// Fragt die KI und liefert das JSON der Einordnung.
///
/// # Errors
///
/// Netzfehler, Fehlerantwort der API oder eine Antwort ohne gültiges JSON.
pub async fn classify(
    client: &reqwest::Client,
    config: &SttConfig,
    transcript: &str,
    meta: &Value,
    manifest: Option<&Value>,
) -> Result<Value, String> {
    let plugin = plugin_of(meta);
    let start = meta
        .get("start")
        .and_then(Value::as_str)
        .unwrap_or("unbekannt");
    let mut system = SYSTEM.to_owned();
    if let Some(extra) = instruction(manifest, plugin) {
        system.push_str("\nZusätzliche Anweisung des Plugins: ");
        system.push_str(&extra);
    }
    let content = chat(
        client,
        config,
        &system,
        &format!("Aufnahmezeitpunkt: {start}\nPlugin: {plugin}\nTranskript:\n{transcript}"),
        true,
    )
    .await?;
    let result: Value =
        serde_json::from_str(&content).map_err(|e| format!("Einordnung kein JSON: {e}"))?;
    if !result.get("eintraege").is_some_and(Value::is_array) {
        return Err("Einordnung ohne Liste „eintraege“".into());
    }
    Ok(json!({"plugin": plugin, "eintraege": result["eintraege"]}))
}

/// Eine Anfrage an `/chat/completions`; liefert den Text der Antwort.
/// `json` verlangt eine JSON-Antwort.
///
/// # Errors
///
/// Netzfehler, Fehlerantwort der API oder Antwort ohne Inhalt.
pub async fn chat(
    client: &reqwest::Client,
    config: &SttConfig,
    system: &str,
    user: &str,
    json: bool,
) -> Result<String, String> {
    let mut body = json!({
        "model": config.chat_model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
    });
    if json {
        body["response_format"] = json!({"type": "json_object"});
    }
    let response = client
        .post(format!(
            "{}/chat/completions",
            config.base_url.trim_end_matches('/')
        ))
        .bearer_auth(&config.api_key)
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| format!("Anfrage gescheitert: {e}"))?;
    let status = response.status();
    let text = response.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!(
            "API antwortet {status}: {}",
            text.chars().take(300).collect::<String>()
        ));
    }
    let answer: Value =
        serde_json::from_str(&text).map_err(|e| format!("Antwort kein JSON: {e}"))?;
    answer
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "Antwort ohne Inhalt".to_owned())
}

/// Ordnet das Transkript von `<dir>/<id>` ein und schreibt `<id>.einordnung.json`.
pub async fn classify_and_store(
    client: &reqwest::Client,
    config: &SttConfig,
    dir: &Path,
    id: &str,
    transcript: &str,
) {
    let read_json = |p: std::path::PathBuf| async move {
        tokio::fs::read_to_string(p)
            .await
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    };
    let meta = read_json(dir.join(format!("{id}.json")))
        .await
        .unwrap_or(Value::Null);
    // dir ist <data_dir>/aufnahmen/<tag>.
    let manifest = match dir.parent().and_then(Path::parent) {
        Some(root) => read_json(root.join("manifest.json")).await,
        None => None,
    };
    match classify(client, config, transcript, &meta, manifest.as_ref()).await {
        Ok(result) => {
            let n = result["eintraege"].as_array().map_or(0, Vec::len);
            match crate::store(
                dir,
                &format!("{id}.einordnung.json"),
                result.to_string().as_bytes(),
            )
            .await
            {
                Ok(()) => println!("Einordnung {id}: {n} Einträge"),
                Err(err) => eprintln!("Einordnung {id} nicht gespeichert: {err}"),
            }
        }
        Err(err) => eprintln!("Einordnung {id} gescheitert: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_instruction_comes_from_manifest() {
        let manifest =
            json!({"plugins":[{"id":"einkauf","name":"Einkauf","anweisung":"Nur Artikel"}]});
        assert_eq!(
            instruction(Some(&manifest), "einkauf").as_deref(),
            Some("Nur Artikel")
        );
        assert_eq!(instruction(Some(&manifest), "auto"), None);
        assert_eq!(instruction(None, "einkauf"), None);
        assert_eq!(plugin_of(&json!({"plugin":"einkauf"})), "einkauf");
        assert_eq!(plugin_of(&Value::Null), "auto");
    }
}
