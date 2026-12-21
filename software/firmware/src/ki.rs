//! Transkription und Einordnung über die OpenAI-API direkt am Gerät (Spezifikation 11).
//!
//! Läuft im Netz-Thread, sobald WLAN steht: Jede Aufnahme ohne `<id>.txt` geht (in Teilen
//! von höchstens zehn Minuten) an `/audio/transcriptions`, das Transkript an
//! `/chat/completions`; Ergebnis liegen als `<id>.txt` und `<id>.einordnung.json` neben dem
//! WAV, im selben Format wie beim Host. Fehlt das Netz, holt der nächste Durchlauf nach.
//!
//! Der Schlüssel liegt in NVS (`openai_key`), kommt nur über die Einrichtungsseite hinein und
//! wird weder geloggt noch zurückgeschickt. Auch Fehlertexte der API bleiben aus dem Log, weil
//! sie Teile des Schlüssels enthalten können. Transkripte stehen nie im Log.
//!
//! Konsole: `ki` (jetzt verarbeiten), `ki-kosten`, `ki-basis <url>|-`, `ki-modell stt|chat <name>|-`,
//! `ki-fehler-loeschen` (gesperrte Aufnahmen noch einmal versuchen), `ki-neu` (alle Ergebnisse löschen, Zähler auf null).
//!
//! Kein Funk während der Aufnahme: Beginnt eine, schaltet die Hauptschleife das WLAN hart ab
//! ([`crate::netz::Netz::radio_off`]); laufende Aufrufe scheitern sofort und der Durchlauf
//! endet ohne Wartezeit.
//!
//! shortcut: Die Zeitüberschreitung gilt je Socket-Operation, nicht je Anfrage. Aufrüsten mit
//! Gesamtfrist, wenn ein hängender Server den Netz-Thread zu lange hält.

use std::fs::{self, File};
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use cerebro_core::ki as calc;
use cerebro_core::recording::{RESULT_MIN_FREE, WAV_HEADER_LEN, wav_header};
use cerebro_core::rtc;
use esp_idf_svc::http::Method;
use esp_idf_svc::http::client::{Configuration as HttpConfig, EspHttpConnection};
use esp_idf_svc::nvs::{EspNvs, NvsDefault};
use log::{info, warn};

use crate::aufnahme::ROOT;
use crate::ki_antwort as antwort;
use crate::netz::get_str;
use crate::sd::MOUNT_POINT;

const DEFAULT_BASE: &str = "https://api.openai.com/v1";
/// Stand 19.12.2026 (Spezifikation 11); Namen ändern sich, deshalb in NVS überschreibbar.
const DEFAULT_STT: &str = "gpt-transcribe";
const DEFAULT_CHAT: &str = "gpt-6-luna";
/// Größte Antwort, die gelesen wird.
const MAX_REPLY: usize = 64 * 1024;
const CHUNK: usize = 4096;

/// Zugang und Modelle aus NVS.
pub struct Config {
    key: String,
    base: String,
    stt_model: String,
    chat_model: String,
}

/// Wartezeit nach Netz- und Serverfehlern.
const RETRY_WAIT: Duration = Duration::from_secs(30 * 60);
/// Wartezeit nach Fehlern, die sich nicht von selbst beheben (Schlüssel, Guthaben, Modellname).
const LONG_WAIT: Duration = Duration::from_secs(6 * 3600);

/// Wie ein Aufruf scheiterte.
enum Failure {
    /// Durchlauf beenden und erst nach der Wartezeit wieder versuchen; jeder Versuch lädt
    /// sonst bis zu 19 MB hoch und kostet Funk und Akku.
    Stop(String, Duration),
    /// Aufnahme dauerhaft unbrauchbar (zum Beispiel Ton kaputt): sie bekommt `<id>.ki-fehler`
    /// und wird nicht erneut gesendet (`ki-fehler-loeschen` hebt das auf).
    Skip(String),
}

type Step<T> = Result<T, Failure>;
/// Schreibt den Anfragekörper in die offene Verbindung.
type Body<'a> = &'a mut dyn FnMut(&mut EspHttpConnection) -> Result<(), Box<dyn std::error::Error>>;

/// Liest die Einstellungen; `None` ohne Schlüssel oder ohne bestätigten Datenschutzhinweis.
pub fn config(settings: &EspNvs<NvsDefault>) -> Option<Config> {
    let key = get_str(settings, "openai_key")?;
    get_str(settings, "datenschutz_ok").filter(|v| v == "1")?;
    let or = |k: &str, d: &str| get_str(settings, k).unwrap_or_else(|| d.to_owned());
    Some(Config {
        key,
        base: or("ki_basis", DEFAULT_BASE)
            .trim_end_matches('/')
            .to_owned(),
        stt_model: or("ki_stt", DEFAULT_STT),
        chat_model: or("ki_chat", DEFAULT_CHAT),
    })
}

fn root() -> String {
    format!("{MOUNT_POINT}{ROOT}")
}

/// Alle Aufnahmen, für die noch etwas zu tun ist: Transkript fehlt oder die Einordnung
/// (Fragen werden nur transkribiert; ihre Antwort kommt mit Nr. 5).
pub fn pending() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(days) = fs::read_dir(format!("{}/aufnahmen", root())) else {
        return out;
    };
    for day in days.flatten() {
        let Ok(files) = fs::read_dir(day.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            let Some(stem) = path.to_str().and_then(|p| p.strip_suffix(".json")) else {
                continue;
            };
            if stem.ends_with(".einordnung") || Path::new(&format!("{stem}.ki-fehler")).exists() {
                continue;
            }
            let transcribed = Path::new(&format!("{stem}.txt")).exists();
            let classified = Path::new(&format!("{stem}.einordnung.json")).exists();
            if transcribed && classified {
                continue;
            }
            if transcribed
                && fs::read_to_string(&path).is_ok_and(|j| antwort::meta(&j).0 == "frage")
            {
                continue;
            }
            out.push(path);
        }
    }
    out.sort();
    out
}

/// Setzt die Systemzeit aus der Uhr. TLS prüft damit die Gültigkeit der Zertifikate; ohne
/// Stellen steht sie auf 1970 und jede Verbindung scheitert.
///
/// shortcut: Die Uhr geht nach dem Bauzeitpunkt oder dem letzten Host-Sync; ein Zeitserver
/// (SNTP) stellt sie nicht. Aufrüsten, wenn die Uhr merklich abweicht.
pub fn set_system_clock(now: &rtc::DateTime) {
    let tv = esp_idf_svc::sys::timeval {
        tv_sec: rtc::to_unix_berlin(now),
        tv_usec: 0,
    };
    // SAFETY: `tv` ist gültig, die Zeitzone darf `NULL` sein.
    let rc = unsafe { esp_idf_svc::sys::settimeofday(&raw const tv, core::ptr::null()) };
    if rc != 0 {
        warn!("KI: Systemzeit nicht gestellt ({rc})");
    }
}

/// Verarbeitet alle wartenden Aufnahmen. Bricht beim ersten Fehler ab, der nicht an der
/// einzelnen Aufnahme liegt, und liefert dann die Zeit, die der Aufrufer bis zum nächsten
/// Versuch warten soll.
pub fn run(
    cfg: &Config,
    settings: &EspNvs<NvsDefault>,
    todo: &[PathBuf],
    recording: &AtomicBool,
) -> Option<Duration> {
    if clock_month().is_none() {
        warn!("KI: Systemzeit nicht gestellt, TLS würde Zertifikate ablehnen");
        return Some(RETRY_WAIT);
    }
    for json in todo {
        if recording.load(Ordering::SeqCst) {
            info!("KI: Aufnahme läuft, Verarbeitung unterbrochen");
            return Some(Duration::ZERO);
        }
        match process(cfg, settings, json, recording) {
            Ok(()) => {}
            Err(Failure::Stop(why, wait)) => {
                warn!("KI: {why}, nächster Versuch in {} min", wait.as_secs() / 60);
                return Some(wait);
            }
            Err(Failure::Skip(why)) => {
                warn!("KI: {json:?} übersprungen: {why}");
                if let Some(stem) = json.to_str().and_then(|p| p.strip_suffix(".json")) {
                    let _ = fs::write(format!("{stem}.ki-fehler"), why);
                }
            }
        }
    }
    None
}

fn process(
    cfg: &Config,
    settings: &EspNvs<NvsDefault>,
    json_path: &Path,
    recording: &AtomicBool,
) -> Step<()> {
    let stem = json_path
        .to_str()
        .and_then(|p| p.strip_suffix(".json"))
        .ok_or_else(|| Failure::Skip("Dateiname".into()))?;
    let meta_text = fs::read_to_string(json_path)
        .map_err(|e| Failure::Skip(format!("Metadaten nicht lesbar: {e}")))?;
    let (art, plugin, start) = antwort::meta(&meta_text);
    let txt = format!("{stem}.txt");
    let id = stem.rsplit('/').next().unwrap_or(stem);

    let transcript = if let Ok(text) = fs::read_to_string(&txt) {
        text
    } else {
        let text = transcribe(cfg, settings, stem, recording)?;
        store(&txt, text.as_bytes())?;
        remove_parts(stem);
        info!("KI: {id} transkribiert, {} Zeichen", text.chars().count());
        text
    };
    let classified = format!("{stem}.einordnung.json");
    if art == "frage" || Path::new(&classified).exists() {
        return Ok(());
    }
    let list = if transcript.trim().is_empty() {
        Vec::new()
    } else {
        classify(cfg, settings, &plugin, &start, &transcript, recording)?
    };
    let count = list.len();
    store(
        &classified,
        antwort::einordnung_json(&plugin, list).as_bytes(),
    )?;
    info!("KI: {id} eingeordnet, {count} Einträge");
    Ok(())
}

/// Schreibt über eine Hilfsdatei, damit eine abgebrochene Schreibung kein halbes Ergebnis
/// hinterlässt, das später als fertig gilt.
fn store(path: &str, data: &[u8]) -> Step<()> {
    let tmp = format!("{path}.tmp");
    // FatFS überschreibt beim Umbenennen nicht; ein altes, unlesbares Ergebnis muss weg.
    fs::write(&tmp, data)
        .and_then(|()| {
            let _ = fs::remove_file(path);
            fs::rename(&tmp, path)
        })
        .map_err(|e| Failure::Stop(format!("Karte: {e}"), RETRY_WAIT))
}

/// Löscht die Zwischenergebnisse langer Aufnahmen.
fn remove_parts(stem: &str) {
    let mut index = 0;
    while fs::remove_file(format!("{stem}.teil{index}")).is_ok() {
        index += 1;
    }
}

fn transcribe(
    cfg: &Config,
    settings: &EspNvs<NvsDefault>,
    stem: &str,
    recording: &AtomicBool,
) -> Step<String> {
    let broken = |e: &dyn std::fmt::Display| Failure::Skip(format!("WAV nicht lesbar: {e}"));
    let mut wav = File::open(format!("{stem}.wav")).map_err(|e| broken(&e))?;
    let size = wav.metadata().map_err(|e| broken(&e))?.len();
    if size < WAV_HEADER_LEN as u64 {
        return Err(Failure::Skip("WAV kürzer als der Dateikopf".into()));
    }
    let data_len = u32::try_from(size - WAV_HEADER_LEN as u64).unwrap_or(u32::MAX);
    let parts = calc::part_count(data_len);
    let mut text = String::new();
    for index in 0..parts {
        let (start, len) = calc::part_range(data_len, index);
        // Jeder Teil wird bezahlt: Ergebnis sofort sichern, damit ein Fehler im nächsten Teil
        // die vorigen nicht noch einmal kostet.
        let saved = format!("{stem}.teil{index}");
        let part = if parts > 1
            && let Ok(t) = fs::read_to_string(&saved)
        {
            t
        } else if len == 0 {
            String::new()
        } else {
            let t = transcribe_part(cfg, &mut wav, start, len, recording)?;
            add_usage(settings, len.div_ceil(calc::BYTES_PER_SECOND), 0, 0);
            if parts > 1 {
                store(&saved, t.as_bytes())?;
            }
            t
        };
        if !text.is_empty() && !part.is_empty() {
            text.push(' ');
        }
        text.push_str(&part);
    }
    Ok(text)
}

fn transcribe_part(
    cfg: &Config,
    wav: &mut File,
    start: u32,
    len: u32,
    recording: &AtomicBool,
) -> Step<String> {
    // Teil als eigene WAV-Datei: Kopf neu, Ton ab `start` aus der Datei.
    let boundary = "----cerebro-7f3a9c";
    let head = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\n{}\r\n\
         --{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"aufnahme.wav\"\r\n\
         Content-Type: audio/wav\r\n\r\n",
        cfg.stt_model
    );
    let tail = format!("\r\n--{boundary}--\r\n");
    let total = head.len() + WAV_HEADER_LEN + len as usize + tail.len();
    wav.seek(SeekFrom::Start(WAV_HEADER_LEN as u64 + u64::from(start)))
        .map_err(|e| Failure::Skip(format!("WAV nicht lesbar: {e}")))?;
    let mut buf = vec![0u8; CHUNK];
    let (status, body) = request(
        cfg,
        "/audio/transcriptions",
        &format!("multipart/form-data; boundary={boundary}"),
        total,
        recording,
        Duration::from_secs(120),
        &mut |conn| {
            conn.write_all(head.as_bytes())?;
            conn.write_all(&wav_header(len))?;
            let mut left = len as usize;
            while left > 0 {
                // Beginnt eine Aufnahme, bricht der Upload ab: kein Funk neben dem Mikrofon.
                if recording.load(Ordering::SeqCst) {
                    return Err("Aufnahme gestartet".into());
                }
                let n = wav.read(&mut buf[..left.min(CHUNK)])?;
                if n == 0 {
                    return Err("WAV zu kurz".into());
                }
                conn.write_all(&buf[..n])?;
                left -= n;
            }
            conn.write_all(tail.as_bytes())?;
            Ok(())
        },
    )?;
    check(status, &body)?;
    antwort::transcript_text(&body).ok_or_else(|| Failure::Skip("Antwort ohne Feld „text“".into()))
}

fn classify(
    cfg: &Config,
    settings: &EspNvs<NvsDefault>,
    plugin: &str,
    start: &str,
    transcript: &str,
    recording: &AtomicBool,
) -> Step<Vec<serde_json::Value>> {
    let manifest = fs::read_to_string(format!("{}/manifest.json", root())).unwrap_or_default();
    let system = antwort::system_prompt(antwort::plugin_instruction(&manifest, plugin).as_deref());
    let body = antwort::chat_body(
        &cfg.chat_model,
        &system,
        &antwort::user_prompt(start, plugin, transcript),
    );
    let (status, reply) = request(
        cfg,
        "/chat/completions",
        "application/json",
        body.len(),
        recording,
        Duration::from_secs(60),
        &mut |conn| {
            conn.write_all(body.as_bytes())?;
            Ok(())
        },
    )?;
    check(status, &reply)?;
    let (content, tokens_in, tokens_out) =
        antwort::chat_content(&reply).ok_or_else(|| Failure::Skip("Antwort ohne Inhalt".into()))?;
    add_usage(settings, 0, tokens_in, tokens_out);
    // Eine unbrauchbare Ausgabe des Modells sperrt die Aufnahme (Transkript bleibt erhalten);
    // `ki-fehler-loeschen` versucht es noch einmal. Die Token sind schon gezählt und bezahlt.
    antwort::entries(&content).ok_or_else(|| Failure::Skip("Einordnung kein JSON".into()))
}

fn check(status: u16, body: &[u8]) -> Step<()> {
    let code = antwort::error_code(body);
    let stop = |what: &str, wait| Failure::Stop(format!("OpenAI {status} ({code}): {what}"), wait);
    match status {
        200 => Ok(()),
        401 | 403 => Err(stop(
            "Schlüssel abgelehnt, Einrichtungsseite prüfen",
            LONG_WAIT,
        )),
        429 if code.contains("insufficient_quota") => {
            Err(stop("Guthaben oder Kostenlimit erreicht", LONG_WAIT))
        }
        429 | 500..=599 => Err(stop("später noch einmal", RETRY_WAIT)),
        // Falscher Modellname oder falsche Basisadresse trifft jede Aufnahme gleich.
        404 => Err(stop("Modell oder Adresse prüfen", LONG_WAIT)),
        400 if code.contains("model") => Err(stop("Modellname prüfen", LONG_WAIT)),
        _ => Err(Failure::Skip(format!("OpenAI antwortet {status} ({code})"))),
    }
}

/// Ein POST an die API. Netzfehler und Abbrüche beenden den Durchlauf (`Failure::Stop`).
/// Jeder kostet Geld: ohne Platz für das Ergebnis auf der Karte wird nichts gesendet.
fn request(
    cfg: &Config,
    path: &str,
    content_type: &str,
    len: usize,
    recording: &AtomicBool,
    timeout: Duration,
    body: Body<'_>,
) -> Step<(u16, Vec<u8>)> {
    if !crate::sd::has_room(RESULT_MIN_FREE) {
        return Err(Failure::Stop("Karte voll".into(), RETRY_WAIT));
    }
    // Beginnt eine Aufnahme, schaltet die Hauptschleife das WLAN ab und alle Aufrufe scheitern:
    // Das ist gewollt und soll sofort wieder versucht werden, sobald die Aufnahme vorbei ist.
    let net = |e: &dyn std::fmt::Display| {
        if recording.load(Ordering::SeqCst) {
            Failure::Stop("Aufnahme läuft".into(), Duration::ZERO)
        } else {
            Failure::Stop(format!("Netz: {e}"), RETRY_WAIT)
        }
    };
    let mut conn = EspHttpConnection::new(&HttpConfig {
        timeout: Some(timeout),
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    })
    .map_err(|e| net(&e))?;
    let auth = format!("Bearer {}", cfg.key);
    let len = len.to_string();
    conn.initiate_request(
        Method::Post,
        &format!("{}{path}", cfg.base),
        &[
            ("Authorization", auth.as_str()),
            ("Content-Type", content_type),
            ("Content-Length", len.as_str()),
        ],
    )
    .map_err(|e| net(&e))?;
    body(&mut conn).map_err(|e| net(&e))?;
    conn.initiate_response().map_err(|e| net(&e))?;
    let status = conn.status();
    let mut reply = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        let n = conn.read(&mut buf).map_err(|e| net(&e))?;
        if n == 0 {
            break;
        }
        reply.extend_from_slice(&buf[..n]);
        if reply.len() > MAX_REPLY {
            return Err(Failure::Skip("Antwort zu groß".into()));
        }
    }
    Ok((status, reply))
}

/// Nutzung im laufenden Monat (Ortszeit).
#[derive(Default)]
pub struct Usage {
    pub stt_seconds: u32,
    pub tokens_in: u32,
    pub tokens_out: u32,
}

impl Usage {
    pub fn micro_usd(&self) -> u64 {
        calc::estimate_micro_usd(self.stt_seconds, self.tokens_in, self.tokens_out)
    }
}

/// Jahr und Monat der Systemzeit als `JJJJMM`; `None`, solange die Zeit nicht gestellt ist
/// (vor dem Bauzeitpunkt der Firmware). Ein falscher Monat würde die Zähler überschreiben.
fn clock_month() -> Option<u32> {
    let unix = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_secs();
    if unix < env!("CEREBRO_BUILD_UNIX").parse().ok()? {
        return None;
    }
    let dt = rtc::from_unix_berlin(unix)?;
    Some(u32::from(dt.date.year) * 100 + u32::from(dt.date.month))
}

/// Zähler des laufenden Monats; ein neuer Monat beginnt bei null.
pub fn usage(settings: &EspNvs<NvsDefault>) -> Usage {
    let get = |k: &str| settings.get_u32(k).ok().flatten().unwrap_or(0);
    if Some(get("k_monat")) != clock_month() {
        return Usage::default();
    }
    Usage {
        stt_seconds: get("k_stt"),
        tokens_in: get("k_in"),
        tokens_out: get("k_out"),
    }
}

fn add_usage(settings: &EspNvs<NvsDefault>, stt_seconds: u32, tokens_in: u32, tokens_out: u32) {
    let Some(month) = clock_month() else {
        warn!("KI: Zähler nicht gespeichert, Systemzeit nicht gestellt");
        return;
    };
    let now = usage(settings);
    let result = settings
        .set_u32("k_monat", month)
        .and(settings.set_u32("k_stt", now.stt_seconds.saturating_add(stt_seconds)))
        .and(settings.set_u32("k_in", now.tokens_in.saturating_add(tokens_in)))
        .and(settings.set_u32("k_out", now.tokens_out.saturating_add(tokens_out)));
    if let Err(err) = result {
        warn!("KI: Zähler nicht gespeichert: {err}");
    }
}

/// Text für die Einrichtungsseite, zum Beispiel „12 min Aufnahme, geschätzt 0,06 USD“.
pub fn usage_text(settings: &EspNvs<NvsDefault>) -> String {
    let u = usage(settings);
    let micro = u.micro_usd();
    format!(
        "{} min Aufnahme, geschätzt {},{:02} USD",
        u.stt_seconds.div_ceil(60),
        micro / 1_000_000,
        micro % 1_000_000 / 10_000
    )
}

/// Löscht Dateien neben den Aufnahmen, deren Name auf eines der Enden passt; liefert die Zahl.
fn remove_derived(endings: &[&str]) -> usize {
    let Ok(days) = fs::read_dir(format!("{}/aufnahmen", root())) else {
        return 0;
    };
    let mut n = 0;
    for day in days.flatten() {
        let Ok(files) = fs::read_dir(day.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            let name = path.to_string_lossy();
            if endings.iter().any(|e| name.ends_with(e)) && fs::remove_file(&path).is_ok() {
                n += 1;
            }
        }
    }
    n
}

/// Konsolenbefehle; `true`, wenn die Zeile einer davon war. `wake` stößt den Netz-Thread an.
pub fn console(line: &str, settings: &EspNvs<NvsDefault>, wake: &dyn Fn()) -> bool {
    let line = line.trim();
    if line == "ki" {
        wake();
        return true;
    }
    if line == "ki-kosten" {
        info!("KI: diesen Monat {}", usage_text(settings));
        return true;
    }
    if line == "ki-fehler-loeschen" {
        info!("KI: {} Sperren aufgehoben", remove_derived(&[".ki-fehler"]));
        return true;
    }
    // Prüfhilfe: Transkripte und Einordnungen löschen, die Aufnahmen bleiben. Danach wird alles
    // noch einmal an OpenAI gesendet und bezahlt.
    if line == "ki-neu" {
        let n = remove_derived(&[".txt", ".einordnung.json", ".ki-fehler"]);
        for key in ["k_monat", "k_stt", "k_in", "k_out"] {
            let _ = settings.remove(key);
        }
        info!("KI: {n} Ergebnisdateien gelöscht, Kostenzähler auf null, die Aufnahmen bleiben");
        return true;
    }
    let (key, value) = if let Some(v) = line.strip_prefix("ki-basis ") {
        ("ki_basis", v.trim())
    } else if let Some(v) = line.strip_prefix("ki-modell stt ") {
        ("ki_stt", v.trim())
    } else if let Some(v) = line.strip_prefix("ki-modell chat ") {
        ("ki_chat", v.trim())
    } else {
        return false;
    };
    let result = if value == "-" {
        settings.remove(key).map(|_| "zurückgesetzt")
    } else if key == "ki_basis" && !antwort::base_allowed(value) {
        warn!(
            "Konsole: Adresse mit https://, oder http:// nur im lokalen Netz (192.168.x.x, 10.x.x.x, 172.16-31.x.x)"
        );
        return true;
    } else if key != "ki_basis" && !antwort::model_name_ok(value) {
        warn!("Konsole: Modellname aus Buchstaben, Ziffern, . _ - (höchstens 64)");
        return true;
    } else {
        settings.set_str(key, value).map(|()| "gespeichert")
    };
    match result {
        Ok(what) => info!("Konsole: {key} {what}"),
        Err(err) => warn!("Konsole: {key} nicht gespeichert: {err}"),
    }
    true
}
