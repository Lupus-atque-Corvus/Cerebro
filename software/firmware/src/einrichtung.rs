//! Einrichtungsseite am Gerät (Spezifikation 11).
//!
//! Das Gerät öffnet ein eigenes WLAN (WPA2, Passwort steht auf dem Display) mit einer
//! Seite für bis zu drei WLAN-Netze, den OpenAI-Schlüssel und optional den PC-Host.
//! Eingaben landen im NVS. Werte (Passwörter, Schlüssel, Token) erscheinen nie im Log
//! und werden nie zurück an den Browser geschickt; ein leeres Feld lässt den alten
//! Wert stehen.
//!
//! Läuft im Netz-Thread, der das WLAN-Modem besitzt. Ende: gespeichert (nach kurzer
//! Frist), Abbruch, [`TIMEOUT`] oder eine Aufnahme (kein Funk während der Aufnahme).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use cerebro_core::einrichtung::{
    PASSWORD_LEN, SETUP_URL, form_value, password, plausible_openai_key, valid_wifi,
};
use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::{Configuration as ServerConfig, EspHttpServer};
use esp_idf_svc::io::{EspIOError, Write};
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use esp_idf_svc::sys;
use esp_idf_svc::wifi::{
    AccessPointConfiguration, AuthMethod, BlockingWifi, ClientConfiguration, Configuration,
    EspWifi, WifiDeviceId,
};
use log::{info, warn};

use crate::netz::{Status, get_str};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// So lange bleibt das Einrichtungs-WLAN höchstens an.
const TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// Nach dem Speichern bleibt es noch kurz an, damit die Antwortseite ankommt.
const GRACE: Duration = Duration::from_secs(20);
/// Netze, die die Seite anbietet (die Konsole kennt [`MAX_NETWORKS`]).
const SLOTS: u8 = 3;
/// Größter angenommener Formularkörper.
const MAX_BODY: usize = 4096;
/// Puffer für ein dekodiertes Feld.
const FIELD: usize = 256;
/// Längster gespeicherter Wert für Host-Adresse und Token (`get_str` liest bis 255 Zeichen).
const MAX_STORED: usize = 200;

/// Zugang zum Einrichtungs-WLAN.
pub struct Access {
    /// Netzname.
    pub ssid: String,
    /// WPA2-Passwort.
    pub password: String,
}

static ACCESS: OnceLock<Access> = OnceLock::new();

/// Zugang, sobald das Einrichtungs-WLAN einmal gestartet wurde.
///
/// shortcut: ein Passwort je Start des Geräts statt je Einrichtung, es steht nur während
/// der Einrichtung auf dem Display; je Einrichtung neu würfeln, wenn Besucher es sich merken könnten.
pub fn access() -> Option<&'static Access> {
    ACCESS.get()
}

/// Öffnet das Einrichtungs-WLAN und bedient die Seite bis zum Ende.
///
/// # Errors
///
/// Wenn WLAN oder Webserver nicht starten.
pub fn run(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    nvs: &EspDefaultNvsPartition,
    status: &Status,
    recording: &AtomicBool,
) -> Res<()> {
    // Erst Funk einschalten, dann würfeln: Der Zufallsgenerator ist nur mit laufendem Funk echt zufällig.
    if !wifi.is_started()? {
        wifi.set_configuration(&Configuration::Client(ClientConfiguration {
            auth_method: AuthMethod::None,
            ..Default::default()
        }))?;
        crate::netz::start_radio(wifi, recording)?;
    }
    let mac = wifi.wifi().get_mac(WifiDeviceId::Ap)?;
    let access = ACCESS.get_or_init(|| make_access(mac));
    wifi.set_configuration(&Configuration::AccessPoint(AccessPointConfiguration {
        ssid: access
            .ssid
            .as_str()
            .try_into()
            .map_err(|_| "SSID zu lang")?,
        password: access
            .password
            .as_str()
            .try_into()
            .map_err(|_| "Passwort zu lang")?,
        auth_method: AuthMethod::WPA2Personal,
        channel: 6,
        max_connections: 2,
        ..Default::default()
    }))?;
    wifi.wait_netif_up()?;
    let ip = wifi.wifi().ap_netif().get_ip_info()?.ip;
    if format!("http://{ip}") != SETUP_URL {
        warn!("Einrichtung: Adresse ist {ip}, das Display zeigt {SETUP_URL}");
    }

    let store = Arc::new(Mutex::new(EspNvs::new(nvs.clone(), "cerebro", true)?));
    let saved = Arc::new(AtomicBool::new(false));
    let server = serve(&store, &saved)?;
    info!(
        "Einrichtung: WLAN {} offen, Seite unter {SETUP_URL}",
        access.ssid
    );
    status.setup_ready.store(true, Ordering::SeqCst);

    let deadline = Instant::now() + TIMEOUT;
    let mut saved_at: Option<Instant> = None;
    loop {
        let why = if status.setup_cancel.load(Ordering::SeqCst) {
            Some("abgebrochen")
        } else if recording.load(Ordering::SeqCst) {
            Some("Aufnahme läuft")
        } else if Instant::now() >= deadline {
            Some("Zeit abgelaufen")
        } else if saved.load(Ordering::SeqCst)
            && saved_at.get_or_insert_with(Instant::now).elapsed() >= GRACE
        {
            Some("gespeichert")
        } else {
            None
        };
        if let Some(why) = why {
            info!("Einrichtung: beendet ({why})");
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    drop(server);
    status.setup_ready.store(false, Ordering::SeqCst);
    let _ = wifi.stop();
    Ok(())
}

/// SSID aus den letzten Bytes der MAC, Passwort aus dem Zufallsgenerator.
fn make_access(mac: [u8; 6]) -> Access {
    let mut random = [0u8; PASSWORD_LEN];
    // SAFETY: Schreibt genau `random.len()` Bytes in den Puffer.
    unsafe { sys::esp_fill_random(random.as_mut_ptr().cast(), random.len()) };
    Access {
        ssid: format!("Cerebro-{:02X}{:02X}", mac[4], mac[5]),
        password: password(random).iter().map(|&b| char::from(b)).collect(),
    }
}

type Store = Arc<Mutex<EspNvs<NvsDefault>>>;

fn serve(store: &Store, saved: &Arc<AtomicBool>) -> Res<EspHttpServer<'static>> {
    let mut server = EspHttpServer::new(&ServerConfig {
        stack_size: 10 * 1024,
        ..Default::default()
    })?;
    let page_store = Arc::clone(store);
    server.fn_handler("/", Method::Get, move |req| -> Result<(), EspIOError> {
        let html = match page_store.lock() {
            Ok(nvs) => form_page(&nvs, &[]),
            Err(_) => {
                return Err(EspIOError(sys::EspError::from_infallible::<
                    { sys::ESP_FAIL },
                >()));
            }
        };
        respond(req, 200, &html)
    })?;
    let post_store = Arc::clone(store);
    let done = Arc::clone(saved);
    server.fn_handler(
        "/speichern",
        Method::Post,
        move |mut req| -> Result<(), EspIOError> {
            // Eine fremde Seite im selben Browser darf keine Host-Adresse unterschieben.
            let foreign = req.header("Origin").is_some_and(|origin| {
                origin.strip_prefix("http://") != Some(req.header("Host").unwrap_or(""))
            });
            if foreign {
                return respond(
                    req,
                    403,
                    &message_page("Bitte die Seite des Geräts benutzen."),
                );
            }
            let mut body = Vec::new();
            let mut buf = [0u8; 512];
            loop {
                let n = req.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                if body.len() + n > MAX_BODY {
                    return respond(req, 413, &message_page("Eingabe zu groß."));
                }
                body.extend_from_slice(&buf[..n]);
            }
            let Ok(text) = std::str::from_utf8(&body) else {
                return respond(req, 400, &message_page("Eingabe nicht lesbar."));
            };
            let Ok(nvs) = post_store.lock() else {
                return respond(req, 500, &message_page("Speicher gesperrt."));
            };
            match apply(text, &nvs) {
                Ok(()) => {
                    done.store(true, Ordering::SeqCst);
                    info!("Einrichtung: Eingaben gespeichert");
                    respond(
                        req,
                        200,
                        &message_page("Gespeichert. Das Gerät beendet die Einrichtung gleich."),
                    )
                }
                Err(errors) => {
                    warn!("Einrichtung: Eingabe abgelehnt ({} Fehler)", errors.len());
                    respond(req, 400, &form_page(&nvs, &errors))
                }
            }
        },
    )?;
    Ok(server)
}

fn respond(
    req: esp_idf_svc::http::server::Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>,
    status: u16,
    html: &str,
) -> Result<(), EspIOError> {
    let mut resp = req.into_response(
        status,
        None,
        &[
            ("Content-Type", "text/html; charset=utf-8"),
            ("Cache-Control", "no-store"),
        ],
    )?;
    resp.write_all(html.as_bytes())
}

/// Wert eines Formularfeldes; fehlt es, ist er leer; ist es ungültig oder zu lang, kommt ein Fehler dazu.
fn take(errors: &mut Vec<String>, body: &str, key: &str) -> String {
    let mut buf = [0u8; FIELD];
    let present = body
        .split('&')
        .any(|p| p.split_once('=').is_some_and(|(k, _)| k == key));
    match form_value(body, key, &mut buf) {
        Some(v) if v.chars().any(char::is_control) => {
            errors.push(format!("Feld „{key}“ enthält Steuerzeichen."));
            String::new()
        }
        Some(v) => v.to_owned(),
        None => {
            if present {
                errors.push(format!("Feld „{key}“ ist ungültig oder zu lang."));
            }
            String::new()
        }
    }
}

/// Prüft das Formular und schreibt alles in den NVS, oder nichts, wenn etwas nicht stimmt.
fn apply(body: &str, nvs: &EspNvs<NvsDefault>) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut writes: Vec<(String, String)> = Vec::new();
    let mut networks = Vec::new();
    for slot in 1..=SLOTS {
        let ssid = take(&mut errors, body, &format!("n{slot}_ssid"));
        let pass = take(&mut errors, body, &format!("n{slot}_pass"));
        networks.push((slot, ssid, pass));
    }
    let key = take(&mut errors, body, "key");
    let confirmed = take(&mut errors, body, "ok") == "1";
    let host_url = take(&mut errors, body, "host_url");
    let host_token = take(&mut errors, body, "host_token");

    for (slot, ssid, pass) in networks {
        if ssid.is_empty() {
            continue;
        }
        let unchanged = pass.is_empty()
            && get_str(nvs, &format!("wlan{slot}_ssid")).as_deref() == Some(ssid.as_str());
        if !unchanged && !valid_wifi(&ssid, &pass) {
            errors.push(format!(
                "Netz {slot}: Name 1 bis 32 Zeichen, Passwort leer oder 8 bis 63 Zeichen."
            ));
            continue;
        }
        writes.push((format!("wlan{slot}_ssid"), ssid));
        if !unchanged {
            writes.push((format!("wlan{slot}_pass"), pass));
        }
    }
    if !key.is_empty() {
        if !confirmed {
            errors.push("Bitte den Hinweis zum Datenschutz bestätigen.".to_owned());
        } else if !plausible_openai_key(&key) {
            errors
                .push("Der Schlüssel sieht nicht wie ein OpenAI-Schlüssel aus (sk-…).".to_owned());
        } else {
            writes.push(("openai_key".to_owned(), key));
            writes.push(("datenschutz_ok".to_owned(), "1".to_owned()));
        }
    }
    if !host_url.is_empty() {
        // Das gespeicherte Token bleibt nur für die gespeicherte Adresse; sonst ginge es an einen fremden Host.
        let same_host = get_str(nvs, "host_url").as_deref() == Some(host_url.as_str())
            && get_str(nvs, "host_token").is_some();
        if !host_url.starts_with("http://") && !host_url.starts_with("https://") {
            errors.push("Host-Adresse beginnt mit http:// oder https://.".to_owned());
        } else if host_url.len() > MAX_STORED || host_token.len() > MAX_STORED {
            errors.push(format!(
                "Host-Adresse und Token höchstens {MAX_STORED} Zeichen."
            ));
        } else if host_token.is_empty() && !same_host {
            errors.push("Bei neuer Host-Adresse das Token neu eingeben.".to_owned());
        } else {
            writes.push(("host_url".to_owned(), host_url));
            if !host_token.is_empty() {
                writes.push(("host_token".to_owned(), host_token));
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // Fehlt mittendrin der Platz, werden die schon geschriebenen Werte zurückgesetzt.
    let mut undo: Vec<(&str, Option<String>)> = Vec::new();
    for (k, v) in &writes {
        undo.push((k, get_str(nvs, k)));
        if nvs.set_str(k, v).is_err() {
            for (key, old) in undo.into_iter().rev() {
                let _ = match old {
                    Some(old) => nvs.set_str(key, &old),
                    None => nvs.remove(key).map(|_| ()),
                };
            }
            return Err(vec![
                "Speichern fehlgeschlagen, nichts geändert.".to_owned(),
            ]);
        }
    }
    Ok(())
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

const STYLE: &str = "body{font:17px/1.5 system-ui,sans-serif;max-width:34rem;margin:0 auto;padding:1rem;background:#f4f1ea;color:#141414}\
h1{font-size:1.6rem}h2{font-size:1rem;text-transform:uppercase;letter-spacing:.06em;border-top:2px solid #141414;padding-top:.6rem;margin-top:1.6rem}\
input[type=text],input[type=password],input[type=url]{width:100%;box-sizing:border-box;font:inherit;padding:.5rem;margin:.15rem 0 .6rem;border:2px solid #141414;background:#fff}\
button{font:inherit;font-weight:600;color:#f4f1ea;background:#141414;border:0;padding:.8rem 1.4rem;margin-top:1rem}\
.fehler{background:#fff;border:2px solid #b00020;padding:.5rem 1rem}.hinweis{border:2px solid #141414;padding:.6rem 1rem;background:#fff}small{color:#4a4a4a}";

fn message_page(text: &str) -> String {
    format!(
        "<!DOCTYPE html><html lang=\"de\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Cerebro</title><style>{STYLE}</style><h1>Cerebro</h1><p>{}</p>",
        esc(text)
    )
}

fn form_page(nvs: &EspNvs<NvsDefault>, errors: &[String]) -> String {
    let mut html = format!(
        "<!DOCTYPE html><html lang=\"de\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Cerebro einrichten</title><style>{STYLE}</style><h1>Cerebro einrichten</h1>"
    );
    if !errors.is_empty() {
        html.push_str("<div class=\"fehler\"><b>Nicht gespeichert:</b><ul>");
        for e in errors {
            html.push_str(&format!("<li>{}</li>", esc(e)));
        }
        html.push_str("</ul></div>");
    }
    html.push_str("<form method=\"post\" action=\"/speichern\" autocomplete=\"off\"><h2>WLAN-Netze</h2><p><small>Leere Felder lassen den gespeicherten Wert unverändert. Passwörter werden nie angezeigt.</small></p>");
    for slot in 1..=SLOTS {
        let ssid = get_str(nvs, &format!("wlan{slot}_ssid")).unwrap_or_default();
        let has_pass = get_str(nvs, &format!("wlan{slot}_pass")).is_some();
        html.push_str(&format!(
            "<label>Netz {slot}: Name<input type=\"text\" name=\"n{slot}_ssid\" value=\"{}\" maxlength=\"32\"></label>\
             <label>Passwort<input type=\"password\" name=\"n{slot}_pass\" maxlength=\"63\" placeholder=\"{}\"></label>",
            esc(&ssid),
            if has_pass { "gespeichert, leer lassen = unverändert" } else { "" },
        ));
    }
    let key_state = if get_str(nvs, "openai_key").is_some() {
        "gespeichert, leer lassen = unverändert"
    } else {
        "sk-…"
    };
    html.push_str(&format!(
        "<h2>OpenAI</h2><p><small>Diesen Monat: {usage} (Schätzung nach den Preisen vom 19.12.2026, ohne Gewähr).</small></p><label>Schlüssel<input type=\"password\" name=\"key\" maxlength=\"200\" placeholder=\"{key_state}\"></label>\
         <div class=\"hinweis\"><b>Hinweis:</b> Aufnahmen und Texte werden zur Verarbeitung an OpenAI gesendet. \
         Aufnahmen anderer Personen ohne deren Wissen sind in Deutschland strafbar (§ 201 StGB); die LED leuchtet bei jeder Aufnahme. \
         Der Schlüssel wird unverschlüsselt im Gerät gespeichert. Setze im OpenAI-Konto ein Kostenlimit. \
         <br><label><input type=\"checkbox\" name=\"ok\" value=\"1\"> Ich habe das gelesen.</label></div>",
        usage = crate::ki::usage_text(nvs),
    ));
    let host_url = get_str(nvs, "host_url").unwrap_or_default();
    let token_state = if get_str(nvs, "host_token").is_some() {
        "gespeichert, leer lassen = unverändert"
    } else {
        ""
    };
    html.push_str(&format!(
        "<h2>PC-Host (optional, Sicherung)</h2><label>Adresse<input type=\"url\" name=\"host_url\" value=\"{}\" placeholder=\"http://192.168.1.10:8484\"></label>\
         <label>Token<input type=\"password\" name=\"host_token\" placeholder=\"{token_state}\"></label>\
         <button type=\"submit\">Speichern</button></form>",
        esc(&host_url),
    ));
    html
}
