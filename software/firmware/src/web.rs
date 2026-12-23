//! Web-Ansicht auf Abruf (Spezifikation 11): Das Gerät verbindet sich mit dem Heimnetz,
//! startet einen Webserver und meldet sich als `cerebro.local` (mDNS). Das Display zeigt
//! Adresse und eine 6-stellige PIN; die Seite zeigt Aufgaben, Termine, Aufnahmen, Suche und
//! Ton. Dieselbe Schnittstelle (`/api/…`) liest später die Android-App.
//!
//! HTTP im Klartext im eigenen WLAN (Entscheidung Traum 20.12.2026). Die PIN gilt, bis die
//! Ansicht endet; nach [`MAX_FAILS`] falschen Eingaben endet sie sofort. Die Ansicht endet
//! außerdem nach [`TIMEOUT`] ohne Zugriff, bei Abbruch am Gerät und, sobald eine Aufnahme
//! beginnt (kein Funk neben dem Mikrofon). PIN und Kennungen erscheinen nie im Log.
//!
//! shortcut: Die Fehlversuche zählen für alle Geräte im Netz zusammen; wer im Heimnetz fünfmal
//! falsch rät, beendet die Ansicht für alle. Je Adresse zählen, wenn das stört.

use std::fs::File;
use std::io::Read as _;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cerebro_core::einrichtung::form_value;
use cerebro_core::web::{PIN_LEN, TOKEN_LEN, ct_eq, pin, token, valid_id};
use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::{Configuration as ServerConfig, EspHttpConnection, EspHttpServer};
use esp_idf_svc::io::{EspIOError, Write};
use esp_idf_svc::mdns::{EspMdns, Protocol};
use esp_idf_svc::netif::EspNetif;
use esp_idf_svc::nvs::{EspNvs, NvsDefault};
use esp_idf_svc::sys;
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use log::{info, warn};
use serde_json::{Value, json};

use crate::daten;
use crate::netz::Status;

type Res<T> = Result<T, Box<dyn std::error::Error>>;
type Request<'a, 'b> = esp_idf_svc::http::server::Request<&'a mut EspHttpConnection<'b>>;

/// Ohne Zugriff so lange bleibt die Ansicht an.
const TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// Falsche PIN-Eingaben, danach endet die Ansicht.
const MAX_FAILS: u8 = 5;
/// Gleichzeitig gültige Sitzungen (Browser, App).
const MAX_SESSIONS: usize = 4;
/// Name im Heimnetz: `cerebro.local`.
const HOSTNAME: &str = "cerebro";
/// So viele der neuesten Aufnahmen durchsucht die Suche und listet die Liste.
const SCAN: usize = 300;
/// Treffer je Suche.
const HITS: usize = 20;
/// Aufnahmen in der Liste.
const LIST: usize = 50;
/// Einträge je Liste (Aufgaben, Termine).
const ENTRIES: usize = 200;
/// Blockgröße beim Senden des Tons.
const CHUNK: usize = 4096;
/// Seite der Web-Ansicht.
const PAGE: &str = include_str!("web_ansicht.html");

/// Was das Display zeigt, solange der Server läuft.
pub struct Info {
    /// Adresse im Heimnetz.
    pub host: String,
    /// IP-Adresse.
    pub ip: String,
    /// PIN.
    pub pin: String,
}

static INFO: Mutex<Option<&'static Info>> = Mutex::new(None);

/// Zugang für das Display, solange die Ansicht läuft.
///
/// shortcut: Jede Ansicht gibt ihre Angaben mit `Box::leak` frei (rund 100 Byte), damit das
/// Display sie als `&'static` hält; bei Tausenden Starts je Gerätelaufzeit durch einen
/// festen Puffer ersetzen.
pub fn info() -> Option<&'static Info> {
    INFO.lock().ok().and_then(|i| *i)
}

fn set_info(info: Option<&'static Info>) {
    if let Ok(mut slot) = INFO.lock() {
        *slot = info;
    }
}

/// Gemeinsamer Zustand des Servers.
struct Shared {
    pin: [u8; PIN_LEN],
    tokens: Mutex<Vec<[u8; TOKEN_LEN]>>,
    fails: AtomicU8,
    last_access: Mutex<Instant>,
}

impl Shared {
    fn touch(&self) {
        if let Ok(mut t) = self.last_access.lock() {
            *t = Instant::now();
        }
    }

    fn idle(&self) -> Duration {
        self.last_access
            .lock()
            .map_or(Duration::ZERO, |t| t.elapsed())
    }

    fn locked(&self) -> bool {
        self.fails.load(Ordering::SeqCst) >= MAX_FAILS
    }

    fn authorized(&self, header: Option<&str>) -> bool {
        let Some(given) = header.and_then(|h| h.strip_prefix("Bearer ")) else {
            return false;
        };
        self.tokens
            .lock()
            .is_ok_and(|t| t.iter().any(|k| ct_eq(k, given.as_bytes())))
    }
}

/// Verbindet sich mit dem Heimnetz und bedient die Ansicht bis zum Ende.
///
/// # Errors
///
/// Wenn kein WLAN erreichbar ist oder der Server nicht startet.
pub fn run(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    settings: &EspNvs<NvsDefault>,
    status: &Status,
    recording: &AtomicBool,
) -> Res<()> {
    if !crate::netz::connect(wifi, settings, recording) {
        status.web_failed.store(true, Ordering::SeqCst);
        return Err("kein WLAN erreichbar".into());
    }
    status.connected.store(true, Ordering::Relaxed);
    let ip = wifi.wifi().sta_netif().get_ip_info()?.ip.to_string();
    // Mit laufendem Funk ist der Zufallsgenerator echt zufällig.
    let mut random = [0u8; 4];
    fill_random(&mut random);
    let pin = pin(random);
    let shared = Arc::new(Shared {
        pin,
        tokens: Mutex::new(Vec::new()),
        fails: AtomicU8::new(0),
        last_access: Mutex::new(Instant::now()),
    });
    let server = serve(&shared)?;
    let mdns = start_mdns(wifi.wifi().sta_netif());
    let host = if mdns.is_some() {
        format!("{HOSTNAME}.local")
    } else {
        ip.clone()
    };
    set_info(Some(Box::leak(Box::new(Info {
        host: host.clone(),
        ip: ip.clone(),
        pin: String::from_utf8_lossy(&pin).into_owned(),
    }))));
    status.web_ready.store(true, Ordering::SeqCst);
    info!("Web-Ansicht: bereit unter http://{host} ({ip})");

    let why = loop {
        if status.web_cancel.load(Ordering::SeqCst) {
            break "abgebrochen";
        }
        if recording.load(Ordering::SeqCst) {
            break "Aufnahme läuft";
        }
        if shared.locked() {
            break "zu viele falsche PINs";
        }
        if shared.idle() >= TIMEOUT {
            break "Zeit abgelaufen";
        }
        std::thread::sleep(Duration::from_millis(250));
    };
    info!("Web-Ansicht: beendet ({why})");
    status.web_ready.store(false, Ordering::SeqCst);
    set_info(None);
    drop(server);
    drop(mdns);
    Ok(())
}

fn fill_random(buf: &mut [u8]) {
    // SAFETY: Schreibt genau `buf.len()` Bytes in den Puffer.
    unsafe { sys::esp_fill_random(buf.as_mut_ptr().cast(), buf.len()) };
}

/// Meldet das Gerät als `cerebro.local`; ohne mDNS bleibt die IP-Adresse.
fn start_mdns(netif: &EspNetif) -> Option<EspMdns> {
    let mut mdns = EspMdns::take()
        .inspect_err(|err| warn!("Web-Ansicht: mDNS nicht verfügbar: {err}"))
        .ok()?;
    mdns.set_hostname(HOSTNAME)
        .and_then(|()| mdns.set_instance_name("Cerebro"))
        .and_then(|()| mdns.add_service(None, "_http", "_tcp", 80, &[]))
        .inspect_err(|err| warn!("Web-Ansicht: mDNS nicht eingerichtet: {err}"))
        .ok()?;
    // mDNS schaltet sich selbst ein, wenn die Schnittstelle ihre Adresse bekommt; hier ist das
    // schon geschehen. Ausdrücklich einschalten und ankündigen; war es schon an, ist das harmlos.
    let _ = mdns.enable_netif(netif, Protocol::V4);
    let _ = mdns.announce_netif(netif, Protocol::V4);
    Some(mdns)
}

fn fail() -> EspIOError {
    EspIOError(sys::EspError::from_infallible::<{ sys::ESP_FAIL }>())
}

fn reply(
    req: Request<'_, '_>,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> Result<(), EspIOError> {
    let mut resp = req.into_response(
        status,
        None,
        &[
            ("Content-Type", content_type),
            ("Cache-Control", "no-store"),
        ],
    )?;
    resp.write_all(body)
}

fn reply_json(req: Request<'_, '_>, status: u16, value: &Value) -> Result<(), EspIOError> {
    reply(
        req,
        status,
        "application/json; charset=utf-8",
        value.to_string().as_bytes(),
    )
}

fn error(req: Request<'_, '_>, status: u16, text: &str) -> Result<(), EspIOError> {
    reply_json(req, status, &json!({ "fehler": text }))
}

/// Körper der Anfrage, höchstens `max` Byte; `None`, wenn er größer ist.
fn read_body(req: &mut Request<'_, '_>, max: usize) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    let mut buf = [0u8; 64];
    loop {
        let n = req.read(&mut buf).ok()?;
        if n == 0 {
            return Some(body);
        }
        if body.len() + n > max {
            return None;
        }
        body.extend_from_slice(&buf[..n]);
    }
}

type Handler = fn(Request<'_, '_>, &Shared) -> Result<(), EspIOError>;

/// Meldet eine Route an, die nur mit gültiger Sitzung antwortet.
fn route(
    server: &mut EspHttpServer<'static>,
    shared: &Arc<Shared>,
    path: &str,
    method: Method,
    handler: Handler,
) -> Res<()> {
    let shared = Arc::clone(shared);
    server.fn_handler(path, method, move |req| -> Result<(), EspIOError> {
        if !shared.authorized(req.header("Authorization")) {
            return error(req, 401, "Bitte anmelden.");
        }
        // Erst jetzt: Fremde Zugriffe sollen Funk und Ansicht nicht offen halten.
        shared.touch();
        handler(req, &shared)
    })?;
    Ok(())
}

fn serve(shared: &Arc<Shared>) -> Res<EspHttpServer<'static>> {
    let mut server = EspHttpServer::new(&ServerConfig {
        stack_size: 10 * 1024,
        uri_match_wildcard: true,
        ..Default::default()
    })?;
    server.fn_handler("/", Method::Get, |req| -> Result<(), EspIOError> {
        reply(req, 200, "text/html; charset=utf-8", PAGE.as_bytes())
    })?;
    let login = Arc::clone(shared);
    server.fn_handler(
        "/api/login",
        Method::Post,
        move |mut req| -> Result<(), EspIOError> {
            if login.locked() {
                return error(req, 429, "Zu viele Versuche.");
            }
            let body = read_body(&mut req, 16).unwrap_or_default();
            if !ct_eq(body.trim_ascii(), &login.pin) {
                let n = login.fails.fetch_add(1, Ordering::SeqCst) + 1;
                warn!("Web-Ansicht: falsche PIN ({n} von {MAX_FAILS})");
                return if n >= MAX_FAILS {
                    error(req, 429, "Zu viele Versuche.")
                } else {
                    error(req, 401, "PIN falsch.")
                };
            }
            let mut random = [0u8; 16];
            fill_random(&mut random);
            let new = token(random);
            if let Ok(mut tokens) = login.tokens.lock() {
                if tokens.len() >= MAX_SESSIONS {
                    tokens.remove(0);
                }
                tokens.push(new);
            }
            login.touch();
            info!("Web-Ansicht: angemeldet");
            reply_json(req, 200, &json!({ "token": String::from_utf8_lossy(&new) }))
        },
    )?;
    route(&mut server, shared, "/api/aufgaben", Method::Get, tasks)?;
    route(
        &mut server,
        shared,
        "/api/termine",
        Method::Get,
        appointments,
    )?;
    route(&mut server, shared, "/api/erledigt", Method::Post, done)?;
    route(&mut server, shared, "/api/suche", Method::Get, search)?;
    route(
        &mut server,
        shared,
        "/api/aufnahmen",
        Method::Get,
        recordings,
    )?;
    route(
        &mut server,
        shared,
        "/api/aufnahme/*",
        Method::Get,
        recording,
    )?;
    Ok(server)
}

fn entry_json(e: &crate::daten_logik::Entry) -> Value {
    json!({ "id": e.id, "art": e.kind.name(), "text": e.text, "faellig": e.due })
}

fn tasks(req: Request<'_, '_>, _: &Shared) -> Result<(), EspIOError> {
    let snap = daten::snapshot();
    let list: Vec<Value> = snap
        .tasks()
        .into_iter()
        .take(ENTRIES)
        .map(entry_json)
        .collect();
    reply_json(req, 200, &json!({ "offen": list }))
}

fn appointments(req: Request<'_, '_>, _: &Shared) -> Result<(), EspIOError> {
    let snap = daten::snapshot();
    let list: Vec<Value> = snap
        .appointments(&crate::uhr::system_date())
        .into_iter()
        .take(ENTRIES)
        .map(entry_json)
        .collect();
    reply_json(req, 200, &json!({ "termine": list }))
}

/// Hakt eine Aufgabe ab; der Körper ist die Kennung des Eintrags.
fn done(mut req: Request<'_, '_>, _: &Shared) -> Result<(), EspIOError> {
    let Some(body) = read_body(&mut req, 64) else {
        return error(req, 413, "Eingabe zu groß.");
    };
    let Ok(id) = std::str::from_utf8(body.trim_ascii()) else {
        return error(req, 400, "Eingabe nicht lesbar.");
    };
    match daten::mark_done(id) {
        Ok(()) => reply_json(req, 200, &json!({ "ok": true })),
        Err(err) if err.to_string() == "unbekannter Eintrag" => {
            error(req, 404, "Eintrag unbekannt.")
        }
        Err(err) => {
            warn!("Web-Ansicht: Abhaken nicht gespeichert: {err}");
            error(req, 500, "Nicht gespeichert.")
        }
    }
}

fn search(req: Request<'_, '_>, _: &Shared) -> Result<(), EspIOError> {
    let query = req.uri().split_once('?').map_or("", |(_, q)| q).to_owned();
    let mut buf = [0u8; 128];
    let q = form_value(&query, "q", &mut buf).unwrap_or("");
    let hits: Vec<Value> = daten::search(q, SCAN, HITS)
        .into_iter()
        .map(|h| json!({ "id": h.id, "ausschnitt": h.snippet }))
        .collect();
    reply_json(req, 200, &json!({ "treffer": hits }))
}

fn recordings(req: Request<'_, '_>, _: &Shared) -> Result<(), EspIOError> {
    let list: Vec<Value> = daten::list_recordings(LIST)
        .into_iter()
        .map(|r| {
            json!({
                "id": r.id, "start": r.start, "dauer_ms": r.duration_ms, "art": r.kind,
                "plugin": r.plugin, "hat_ton": r.has_audio, "vorschau": r.preview,
            })
        })
        .collect();
    reply_json(req, 200, &json!({ "aufnahmen": list }))
}

/// `/api/aufnahme/<id>`: Text und Einträge; `/api/aufnahme/<id>/ton`: die WAV-Datei.
fn recording(req: Request<'_, '_>, _: &Shared) -> Result<(), EspIOError> {
    let path = req.uri().split('?').next().unwrap_or("");
    let rest = path.strip_prefix("/api/aufnahme/").unwrap_or("");
    let (id, audio) = match rest.strip_suffix("/ton") {
        Some(id) => (id.to_owned(), true),
        None => (rest.to_owned(), false),
    };
    if !valid_id(&id) {
        return error(req, 404, "Aufnahme unbekannt.");
    }
    if audio {
        return send_audio(req, &id);
    }
    let snap = daten::snapshot();
    let entries: Vec<Value> = snap.of_recording(&id).into_iter().map(entry_json).collect();
    let has_audio = daten::path_of(&id, "wav").is_some_and(|p| std::fs::metadata(p).is_ok());
    let text = daten::transcript(&id);
    if text.is_none() && entries.is_empty() && !has_audio {
        return error(req, 404, "Aufnahme unbekannt.");
    }
    reply_json(
        req,
        200,
        &json!({ "id": id, "text": text, "eintraege": entries, "hat_ton": has_audio }),
    )
}

fn send_audio(req: Request<'_, '_>, id: &str) -> Result<(), EspIOError> {
    let Some(mut file) = daten::path_of(id, "wav").and_then(|p| File::open(p).ok()) else {
        return error(req, 404, "Kein Ton.");
    };
    // Der Server sendet in Blöcken (Transfer-Encoding: chunked, am Board gesehen); eine Länge im
    // Kopf käme nicht an.
    let mut resp = req.into_response(
        200,
        None,
        &[("Content-Type", "audio/wav"), ("Cache-Control", "no-store")],
    )?;
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = file.read(&mut buf).map_err(|_| fail())?;
        if n == 0 {
            return Ok(());
        }
        resp.write_all(&buf[..n])?;
    }
}
