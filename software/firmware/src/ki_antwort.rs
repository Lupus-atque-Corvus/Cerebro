//! Reine Auswertung der OpenAI-Antworten und Bau der Anweisungen (ohne Netz, ohne Hardware).
//!
//! Liegt als eigene Datei, weil die Firmware auf dem PC keine Tests laufen lässt: Der Host
//! (`cerebro-host`, `tests.rs`) bindet diese Datei per `#[path]` ein und prüft sie dort.
//! Darf deshalb nur `std`, `serde_json` und `cerebro-core` benutzen.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use cerebro_core::rtc::{is_calendar_day, next_day};
use cerebro_core::ui::data::Date;
use serde_json::{Value, json};

/// Höchstzahl Einträge je Aufnahme; mehr gilt als Fehlausgabe der KI.
pub const MAX_ENTRIES: usize = 60;
/// Längster Text eines Eintrags in Zeichen.
const MAX_TEXT: usize = 300;
/// Längste Zeitangabe, die an den Text angehängt wird, in Zeichen.
const MAX_TIME: usize = 60;
/// So viele Tage nach der Aufnahme nennt die Anweisung mit Wochentag.
const CALENDAR_DAYS: usize = 14;

/// Anweisung für die Einordnung. Sprachmodelle verrechnen sich bei Wochentagen, deshalb steht
/// der Kalender in [`user_prompt`] und Unsicheres soll als solches gemeldet werden.
const SYSTEM: &str = "Du ordnest gesprochene Notizen ein. Antworte nur mit JSON der Form \
{\"eintraege\":[{\"art\":\"aufgabe|termin|erinnerung|notiz\",\"text\":\"...\",\"faellig\":\"JJJJ-MM-TT oder JJJJ-MM-TTTHH:MM oder null\",\"zeitangabe\":\"... oder null\",\"sicher\":true}]}. \
Eine Aufnahme kann mehrere Einträge enthalten. Relative Angaben wie „morgen“ beziehen sich auf den Aufnahmezeitpunkt; \
nimm das Datum aus dem Kalender. „faellig“ enthält nur dann eine Uhrzeit, wenn eine genannt wurde. \
„zeitangabe“ ist die Zeitangabe so, wie sie gesprochen wurde. „sicher“ ist nur true, wenn sie genau einen Tag meint, \
bei „bald“, „irgendwann nächste Woche“ oder mehreren möglichen Tagen false. \
Schreibe die Texte kurz, in der Sprache der Aufnahme.";

/// Systemanweisung, optional mit der Anweisung des Plugins.
pub fn system_prompt(plugin_instruction: Option<&str>) -> String {
    match plugin_instruction {
        Some(extra) => format!("{SYSTEM}\nZusätzliche Anweisung des Plugins: {extra}"),
        None => SYSTEM.to_owned(),
    }
}

/// Nutzereingabe der Einordnung, mit Kalender ab dem Tag der Aufnahme.
pub fn user_prompt(start: &str, plugin: &str, transcript: &str) -> String {
    let mut calendar = String::new();
    if let Some(mut date) = start.get(..10).and_then(parse_date) {
        calendar.push_str("Kalender ab dem Tag der Aufnahme:");
        for i in 0..=CALENDAR_DAYS {
            let _ = write!(
                calendar,
                "{} {} {:04}-{:02}-{:02}",
                if i == 0 { "" } else { "," },
                date.weekday().name_de(),
                date.year,
                date.month,
                date.day
            );
            date = next_day(date);
        }
        calendar.push('\n');
    }
    format!("Aufnahmezeitpunkt: {start}\n{calendar}Plugin: {plugin}\nTranskript:\n{transcript}")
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

/// Wartezeit nach Fehlern, die alle Aufnahmen treffen, und erste Wartezeit einer einzelnen.
pub const RETRY_WAIT: Duration = Duration::from_secs(30 * 60);
/// Wartezeit nach Fehlern, die sich nicht von selbst beheben (Schlüssel, Guthaben, Modellname).
const LONG_WAIT: Duration = Duration::from_secs(6 * 3600);
/// Längste Wartezeit einer einzelnen Aufnahme.
const MAX_WAIT: Duration = Duration::from_secs(24 * 3600);

/// Wie ein Aufruf für eine Aufnahme scheiterte.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// Trifft jede Aufnahme gleich (Netz weg, Schlüssel, Guthaben): Durchlauf beenden und erst
    /// nach der Wartezeit wieder versuchen; jeder Versuch lädt sonst bis zu 19 MB hoch und
    /// kostet Funk und Akku.
    Stop(String, Duration),
    /// Vielleicht nur diese Aufnahme oder nur jetzt: mit der nächsten weitermachen, diese
    /// später noch einmal, siehe [`Retries`].
    Retry(String),
    /// Aufnahme dauerhaft unbrauchbar (zum Beispiel Ton kaputt): Sie bekommt `<id>.ki-fehler`
    /// und wird nicht erneut gesendet (`ki-fehler-loeschen` hebt das auf).
    Skip(String),
}

/// Bewertet den Status einer Antwort von OpenAI.
pub fn check(status: u16, body: &[u8]) -> Result<(), Failure> {
    let code = error_code(body);
    let stop = |what: &str, wait| Failure::Stop(format!("OpenAI {status} ({code}): {what}"), wait);
    match status {
        200 => Ok(()),
        401 | 403 => Err(stop(
            "Schlüssel abgelehnt, Einrichtungsseite prüfen",
            LONG_WAIT,
        )),
        400 | 429 if code.contains("insufficient_quota") || code.contains("billing") => {
            Err(stop("Guthaben oder Kostenlimit erreicht", LONG_WAIT))
        }
        429 => Err(stop("später noch einmal", RETRY_WAIT)),
        408 | 409 | 500..=599 => Err(Failure::Retry(format!(
            "OpenAI antwortet {status} ({code})"
        ))),
        // Falscher Modellname oder falsche Basisadresse trifft jede Aufnahme gleich.
        404 => Err(stop("Modell oder Adresse prüfen", LONG_WAIT)),
        400 if code.contains("model") => Err(stop("Modellname prüfen", LONG_WAIT)),
        _ => Err(Failure::Skip(format!("OpenAI antwortet {status} ({code})"))),
    }
}

/// Bewertet den Status einer Antwort des Hosts beim Hochladen.
pub fn check_upload(status: u16) -> Result<(), Failure> {
    let why = format!("Host antwortet {status}");
    match status {
        201 => Ok(()),
        // Token falsch oder Host gestört (auch: seine Festplatte voll) trifft jede Aufnahme gleich.
        401 | 500..=599 => Err(Failure::Stop(why, RETRY_WAIT)),
        _ => Err(Failure::Retry(why)),
    }
}

/// Fehlversuche je Aufnahme (Pfad des JSON) mit dem nächsten erlaubten Zeitpunkt.
///
/// shortcut: Steht nur im RAM, ein Neustart versucht alles sofort wieder; auf die Karte legen,
/// wenn das Gerät oft neu startet und dabei Funk oder Geld verbraucht.
#[derive(Default)]
pub struct Retries(HashMap<String, (u32, Instant)>);

impl Retries {
    /// Merkt einen Fehlversuch und liefert die Wartezeit: 30 min, jedes Mal doppelt so lang,
    /// höchstens 24 h.
    pub fn failed(&mut self, path: &str, now: Instant) -> Duration {
        let fails = self.0.get(path).map_or(0, |entry| entry.0);
        let wait = (RETRY_WAIT * (1 << fails.min(6))).min(MAX_WAIT);
        self.0.insert(path.to_owned(), (fails + 1, now + wait));
        wait
    }

    /// Vergisst die Fehlversuche einer Aufnahme.
    pub fn done(&mut self, path: &str) {
        self.0.remove(path);
    }

    /// Was jetzt an der Reihe ist: zuerst Aufnahmen ohne Fehlversuch, dann nach Zeitpunkt, bei
    /// Gleichstand die Reihenfolge von `paths` (älteste zuerst). Wartende fallen weg.
    pub fn due(&self, mut paths: Vec<String>, now: Instant) -> Vec<String> {
        let next = |path: &String| self.0.get(path).map(|entry| entry.1);
        paths.retain(|path| next(path).is_none_or(|at| at <= now));
        paths.sort_by_key(next);
        paths
    }
}

/// Holt die Einträge aus der Antwort der KI. Modelle setzen das JSON manchmal in einen
/// Codeblock oder schreiben Text davor, deshalb gilt der Bereich von der ersten `{` bis zur
/// letzten `}`. Ungültige Einträge fallen weg, Texte werden gekürzt.
///
/// Ein Datum gilt nur, wenn die KI es für sicher hält und die Uhr bei der Aufnahme stimmte
/// (`clock_ok`). Sonst steht die gesprochene Zeitangabe hinter dem Text: lieber keine
/// Erinnerung als eine am falschen Tag.
///
/// shortcut: kein JSON-Schema im Aufruf (Unterstützung bei `gpt-6-luna` nicht belegt); wenn
/// OpenAI `json_schema` für das Modell bestätigt, in `chat_body` als `response_format` setzen.
pub fn entries(content: &str, clock_ok: bool) -> Option<Vec<Value>> {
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
        let sure = clock_ok && e.get("sicher").and_then(Value::as_bool) == Some(true);
        let faellig = e
            .get("faellig")
            .and_then(Value::as_str)
            .filter(|s| sure && is_due(s));
        let mut text: String = text.chars().take(MAX_TEXT).collect();
        let spoken = e.get("zeitangabe").and_then(Value::as_str).unwrap_or("");
        let spoken: String = spoken.trim().chars().take(MAX_TIME).collect();
        // Nach dem Kürzen, sonst fiele die Zeitangabe bei langen Texten weg.
        if faellig.is_none()
            && !spoken.is_empty()
            && !text.to_lowercase().contains(&spoken.to_lowercase())
        {
            let _ = write!(text, " ({spoken})");
        }
        out.push(json!({ "art": art, "text": text, "faellig": faellig }));
    }
    Some(out)
}

/// Zahl aus genau `len` Ziffern.
fn number(s: &str, len: usize) -> Option<u16> {
    (s.len() == len && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

/// `JJJJ-MM-TT`, nur wenn es den Tag gibt.
fn parse_date(s: &str) -> Option<Date> {
    let mut parts = s.split('-');
    let mut next = |len| number(parts.next()?, len);
    let (year, month, day) = (next(4)?, next(2)?, next(2)?);
    let date = Date::new(year, u8::try_from(month).ok()?, u8::try_from(day).ok()?);
    (parts.next().is_none() && is_calendar_day(date)).then_some(date)
}

/// `JJJJ-MM-TT` oder `JJJJ-MM-TTTHH:MM`; die Oberfläche liest nur diese Formen.
fn is_due(s: &str) -> bool {
    let (date, time) = match s.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (s, None),
    };
    let time_ok = |time: &str| {
        time.split_once(':').is_some_and(|(hour, minute)| {
            number(hour, 2).is_some_and(|h| h < 24) && number(minute, 2).is_some_and(|m| m < 60)
        })
    };
    parse_date(date).is_some() && time.is_none_or(time_ok)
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

/// Felder `art`, `plugin`, `start` und `uhr_sicher` aus den Metadaten einer Aufnahme. Ältere
/// Aufnahmen kennen `uhr_sicher` nicht, dort gilt die Uhr als richtig.
pub fn meta(json: &str) -> (String, String, String, bool) {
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
        v.get("uhr_sicher").and_then(Value::as_bool).unwrap_or(true),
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
