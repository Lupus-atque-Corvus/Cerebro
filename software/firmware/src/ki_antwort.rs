//! Reine Auswertung der OpenAI-Antworten und Bau der Anweisungen (ohne Netz, ohne Hardware).
//!
//! Liegt als eigene Datei, weil die Firmware auf dem PC keine Tests laufen lässt: Der Host
//! (`cerebro-host`, `tests.rs`) bindet diese Datei per `#[path]` ein und prüft sie dort.
//! Darf deshalb nur `std` und `serde_json` benutzen.

use serde_json::{Value, json};

/// Höchstzahl Einträge je Aufnahme; mehr gilt als Fehlausgabe der KI.
const MAX_ENTRIES: usize = 20;
/// Längster Text eines Eintrags in Zeichen.
const MAX_TEXT: usize = 300;

/// Anweisung für die Einordnung; gleicher Wortlaut wie im Host (`classify.rs`), damit beide
/// dieselben Dateien erzeugen.
const SYSTEM: &str = "Du ordnest gesprochene Notizen ein. Antworte nur mit JSON der Form \
{\"eintraege\":[{\"art\":\"aufgabe|termin|erinnerung|notiz\",\"text\":\"...\",\"faellig\":\"JJJJ-MM-TTTHH:MM oder null\"}]}. \
Eine Aufnahme kann mehrere Einträge enthalten. Relative Angaben wie „morgen“ beziehen sich auf den Aufnahmezeitpunkt. \
Schreibe die Texte kurz, in der Sprache der Aufnahme.";

/// Systemanweisung, optional mit der Anweisung des Plugins.
pub fn system_prompt(plugin_instruction: Option<&str>) -> String {
    match plugin_instruction {
        Some(extra) => format!("{SYSTEM}\nZusätzliche Anweisung des Plugins: {extra}"),
        None => SYSTEM.to_owned(),
    }
}

/// Nutzereingabe der Einordnung.
pub fn user_prompt(start: &str, plugin: &str, transcript: &str) -> String {
    format!("Aufnahmezeitpunkt: {start}\nPlugin: {plugin}\nTranskript:\n{transcript}")
}

/// Anfragetext für `/chat/completions`.
pub fn chat_body(model: &str, system: &str, user: &str) -> String {
    json!({
        "model": model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
    })
    .to_string()
}

/// Text aus der Antwort von `/audio/transcriptions` (`{"text": "..."}`).
pub fn transcript_text(body: &[u8]) -> Option<String> {
    let v: Value = serde_json::from_slice(body).ok()?;
    Some(v.get("text")?.as_str()?.trim().to_owned())
}

/// Inhalt und Token-Verbrauch (Eingabe, Ausgabe) aus der Antwort von `/chat/completions`.
pub fn chat_content(body: &[u8]) -> Option<(String, u32, u32)> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let content = v
        .pointer("/choices/0/message/content")?
        .as_str()?
        .to_owned();
    let tokens = |key: &str| {
        v.pointer(&format!("/usage/{key}"))
            .and_then(Value::as_u64)
            .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
    };
    Some((
        content,
        tokens("prompt_tokens"),
        tokens("completion_tokens"),
    ))
}

/// Fehlerart und -code aus einer Fehlerantwort, ohne den Meldungstext: Er enthält bei
/// ungültigem Schlüssel Teile des Schlüssels und darf nicht ins Log.
pub fn error_code(body: &[u8]) -> String {
    let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    let field = |k: &str| {
        v.pointer(&format!("/error/{k}"))
            .and_then(Value::as_str)
            .filter(|s| s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or("-")
            .to_owned()
    };
    format!("{}/{}", field("type"), field("code"))
}

/// Holt die Einträge aus der Antwort der KI. Modelle setzen das JSON manchmal in einen
/// Codeblock oder schreiben Text davor, deshalb gilt der Bereich von der ersten `{` bis zur
/// letzten `}`. Ungültige Einträge fallen weg, Texte werden gekürzt.
///
/// shortcut: kein JSON-Schema im Aufruf (Unterstützung bei `gpt-6-luna` nicht belegt); wenn
/// OpenAI `json_schema` für das Modell bestätigt, in `chat_body` als `response_format` setzen.
pub fn entries(content: &str) -> Option<Vec<Value>> {
    let (from, to) = (content.find('{')?, content.rfind('}')?);
    let v: Value = serde_json::from_str(content.get(from..=to)?).ok()?;
    let list = v.get("eintraege")?.as_array()?;
    let mut out = Vec::new();
    for e in list.iter().take(MAX_ENTRIES) {
        let art = e.get("art").and_then(Value::as_str).unwrap_or("notiz");
        let art = if ["aufgabe", "termin", "erinnerung", "notiz"].contains(&art) {
            art
        } else {
            "notiz"
        };
        let Some(text) = e.get("text").and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        let faellig = e
            .get("faellig")
            .and_then(Value::as_str)
            .filter(|s| is_due(s));
        out.push(json!({
            "art": art,
            "text": text.chars().take(MAX_TEXT).collect::<String>(),
            "faellig": faellig,
        }));
    }
    Some(out)
}

/// `JJJJ-MM-TT` oder `JJJJ-MM-TTTHH:MM`; die Oberfläche liest nur diese Formen.
fn is_due(s: &str) -> bool {
    let b = s.as_bytes();
    let digits =
        |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
    let date = b.len() >= 10
        && digits(0..4)
        && b[4] == b'-'
        && digits(5..7)
        && b[7] == b'-'
        && digits(8..10);
    let num = |r: std::ops::Range<usize>| s.get(r).and_then(|d| d.parse::<u8>().ok()).unwrap_or(99);
    let in_range = date && (1..=12).contains(&num(5..7)) && (1..=31).contains(&num(8..10));
    match b.len() {
        10 => in_range,
        16 => {
            in_range
                && b[10] == b'T'
                && digits(11..13)
                && b[13] == b':'
                && digits(14..16)
                && num(11..13) < 24
                && num(14..16) < 60
        }
        _ => false,
    }
}

/// Datei `<id>.einordnung.json` im Format des Hosts.
pub fn einordnung_json(plugin: &str, entries: Vec<Value>) -> String {
    json!({"plugin": plugin, "eintraege": entries}).to_string()
}

/// Anweisung des Plugins `plugin` aus dem Manifest (Feld `anweisung`, das das Gerät sonst
/// überspringt).
pub fn plugin_instruction(manifest: &str, plugin: &str) -> Option<String> {
    let v: Value = serde_json::from_str(manifest).ok()?;
    v.get("plugins")?
        .as_array()?
        .iter()
        .find(|p| p.get("id").and_then(Value::as_str) == Some(plugin))?
        .get("anweisung")?
        .as_str()
        .map(str::to_owned)
}

/// Felder `art`, `plugin` und `start` aus den Metadaten einer Aufnahme.
pub fn meta(json: &str) -> (String, String, String) {
    let v: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let get = |k: &str, default: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or(default)
            .to_owned()
    };
    (
        get("art", "notiz"),
        get("plugin", "auto"),
        get("start", "unbekannt"),
    )
}

/// Adresse der API: `https://` überall, `http://` nur im lokalen Netz (Test gegen einen Nachbau
/// auf dem PC). Der Schlüssel geht im Klartext dorthin, deshalb nie `http://` ins Internet.
pub fn base_allowed(url: &str) -> bool {
    if url.len() > 100 || !url.is_ascii() || url.chars().any(|c| c.is_ascii_control() || c == ' ') {
        return false;
    }
    if let Some(rest) = url.strip_prefix("https://") {
        return !rest.is_empty();
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split(['/', ':']).next().unwrap_or("");
    let octets: Vec<u8> = host.split('.').filter_map(|o| o.parse().ok()).collect();
    host.split('.').count() == 4
        && octets.len() == 4
        && matches!(
            octets[..],
            [10, ..] | [127, ..] | [192, 168, ..] | [172, 16..=31, ..]
        )
}

/// Modellname: Buchstaben, Ziffern, Punkt, Unterstrich, Bindestrich, höchstens 64 Zeichen;
/// geht unverändert in Anfragekopf und JSON.
pub fn model_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}
