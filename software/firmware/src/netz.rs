//! F5: WLAN und Upload zum Host (Spezifikation 7).
//!
//! Ein eigener Thread wacht nach jeder gespeicherten Aufnahme und sonst alle
//! [`PERIOD`] auf, verbindet sich mit einem der bis zu fünf gespeicherten Netze
//! (das zuletzt genutzte zuerst, dann nach Signalstärke), schickt wartende Aufnahmen an den Host (erst Metadaten,
//! dann WAV), lädt das Manifest und trennt das WLAN wieder (Strom, und kein Funk
//! während der nächsten Aufnahme). Während einer Aufnahme wird nicht gesendet.
//!
//! Zugangsdaten liegen nur in NVS und werden nie geloggt. Eingabe über die Konsole:
//! `wlan <1-5> <ssid>|<passwort>`, `wlan <1-5> -` löscht, `host <url> <token>`.

use std::fs::{self, File};
use std::io::Read as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use cerebro_core::manifest::Manifest;
use cerebro_core::recording::UNFINISHED;
use cerebro_core::wlan::{Network, rank, start_unless_recording};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::http::Method;
use esp_idf_svc::http::client::{Configuration as HttpConfig, EspHttpConnection};
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use esp_idf_svc::wifi::config::ScanConfig;
use esp_idf_svc::wifi::{
    AccessPointInfo, AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi,
};
use log::{info, warn};

/// Fehler im Netz-Thread; landen nur im Log.
type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Bricht mit einer Meldung ab, wenn die Bedingung nicht gilt.
macro_rules! ensure {
    ($cond:expr, $($msg:tt)+) => {
        if !$cond {
            return Err(format!($($msg)+).into());
        }
    };
}

use crate::aufnahme::ROOT;
use crate::bus::Bus;
use crate::ki_antwort::{Failure, RETRY_WAIT, Retries, check_upload};
use crate::sd::MOUNT_POINT;

/// So selten stellt das Gerät die Uhr per Zeitserver.
const TIME_SYNC_PERIOD: Duration = Duration::from_secs(6 * 3600);
/// Wartezeit nach einem fehlgeschlagenen Zeitabgleich.
const TIME_RETRY: Duration = Duration::from_secs(3600);
/// So oft schaut der Thread ohne Anlass nach wartenden Aufnahmen und dem Manifest.
const PERIOD: Duration = Duration::from_secs(15 * 60);
/// So lange darf der Funk zum Einschalten und für einen Suchlauf jeweils brauchen.
const RADIO_TIMEOUT: Duration = Duration::from_secs(10);
/// Höchstzahl gespeicherter Netze (Spezifikation 11).
pub const MAX_NETWORKS: u8 = 5;
/// NVS-Schlüssel: Platz des zuletzt genutzten Netzes.
const LAST_NETWORK: &str = "wlan_zuletzt";
/// Blockgröße beim Senden der WAV-Datei.
const CHUNK: usize = 4096;
/// Größtes Manifest, das geladen wird.
const MAX_MANIFEST: usize = 16 * 1024;

/// Zustand für die Hauptschleife.
#[derive(Default)]
pub struct Status {
    /// Wartende Aufnahmen auf der Karte (Kopfzeile).
    pub pending: AtomicU16,
    /// WLAN gerade verbunden.
    pub connected: AtomicBool,
    /// Neues Manifest liegt auf der Karte.
    pub manifest_loaded: AtomicBool,
    /// Einrichtung angefordert oder aktiv (bis sie endet).
    pub setup_active: AtomicBool,
    /// Einrichtungs-WLAN läuft, Zugang steht in [`crate::einrichtung::access`].
    pub setup_ready: AtomicBool,
    /// Einrichtung soll enden.
    pub setup_cancel: AtomicBool,
    /// Web-Ansicht angefordert oder aktiv (bis sie endet).
    pub web_active: AtomicBool,
    /// Server der Web-Ansicht läuft, Zugang steht in [`crate::web::info`].
    pub web_ready: AtomicBool,
    /// Web-Ansicht soll enden.
    pub web_cancel: AtomicBool,
    /// Web-Ansicht konnte kein WLAN erreichen.
    pub web_failed: AtomicBool,
}

impl Status {
    /// Jemand wartet am Gerät auf Einrichtung oder Web-Ansicht.
    pub fn service_wanted(&self) -> bool {
        self.setup_active.load(Ordering::SeqCst) || self.web_active.load(Ordering::SeqCst)
    }
}

/// Auftrag an den Netz-Thread.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cmd {
    /// Aufnahmen hochladen und Manifest holen.
    Wake,
    /// Wie `Wake` von Hand: Wartezeiten nach Fehlern und bis zum Zeitabgleich entfallen.
    Sync,
    /// Einrichtungs-WLAN öffnen.
    Setup,
    /// Web-Ansicht im Heimnetz öffnen.
    Web,
}

/// Griff der Hauptschleife auf den Netz-Thread.
pub struct Netz {
    tx: Sender<Cmd>,
    /// Gemeinsamer Zustand.
    pub status: Arc<Status>,
}

impl Netz {
    /// Startet den Netz-Thread. `recording` meldet eine laufende Aufnahme.
    ///
    /// # Errors
    ///
    /// Wenn der WLAN-Treiber oder der Thread nicht startet.
    pub fn spawn(
        modem: Modem<'static>,
        nvs: EspDefaultNvsPartition,
        recording: Arc<AtomicBool>,
        bus: Bus,
    ) -> Res<Self> {
        let sysloop = EspSystemEventLoop::take()?;
        let wifi = BlockingWifi::wrap(
            EspWifi::new(modem, sysloop.clone(), Some(nvs.clone()))?,
            sysloop,
        )?;
        let settings = EspNvs::new(nvs.clone(), "cerebro", true)?;
        let status = Arc::new(Status::default());
        let (tx, rx) = channel();
        let thread_status = Arc::clone(&status);
        std::thread::Builder::new()
            .name("netz".into())
            .stack_size(24 * 1024)
            .spawn(move || run(wifi, &settings, &nvs, &rx, &recording, &thread_status, &bus))?;
        // Erster Durchlauf gleich nach dem Start.
        let _ = tx.send(Cmd::Wake);
        Ok(Self { tx, status })
    }

    /// Weckt den Thread, etwa nach einer gespeicherten Aufnahme.
    pub fn wake(&self) {
        let _ = self.tx.send(Cmd::Wake);
    }

    /// Jetzt synchronisieren (Menü, HOCH lang oder Konsole `ki`).
    pub fn sync(&self) {
        let _ = self.tx.send(Cmd::Sync);
    }

    /// Öffnet das Einrichtungs-WLAN (Menü „WLAN“ oder Konsole `einrichtung`).
    pub fn setup(&self) {
        self.status.setup_cancel.store(false, Ordering::SeqCst);
        self.status.setup_active.store(true, Ordering::SeqCst);
        let _ = self.tx.send(Cmd::Setup);
    }

    /// Öffnet die Web-Ansicht (Menü „Web-Ansicht“ oder Konsole `web`).
    pub fn web(&self) {
        self.status.web_cancel.store(false, Ordering::SeqCst);
        self.status.web_failed.store(false, Ordering::SeqCst);
        self.status.web_active.store(true, Ordering::SeqCst);
        let _ = self.tx.send(Cmd::Web);
    }

    /// Beendet die Web-Ansicht vorzeitig.
    pub fn cancel_web(&self) {
        self.status.web_cancel.store(true, Ordering::SeqCst);
    }

    /// Schaltet den Funk sofort ab, wenn eine Aufnahme beginnt: Laufende Verbindungen im
    /// Netz-Thread scheitern, der Thread räumt danach selbst auf. Kein Funk neben dem Mikrofon.
    pub fn radio_off(&self) {
        // SAFETY: Der ESP-IDF-Aufruf ist von jedem Task aus erlaubt; ein Fehler (Funk war
        // schon aus) ist harmlos.
        let _ = unsafe { esp_idf_svc::sys::esp_wifi_stop() };
    }

    /// Beendet die Einrichtung vorzeitig.
    pub fn cancel_setup(&self) {
        self.status.setup_cancel.store(true, Ordering::SeqCst);
    }
}

fn run(
    mut wifi: BlockingWifi<EspWifi<'static>>,
    settings: &EspNvs<NvsDefault>,
    nvs: &EspDefaultNvsPartition,
    rx: &Receiver<Cmd>,
    recording: &AtomicBool,
    status: &Status,
    bus: &Bus,
) {
    // Nächster Zeitabgleich: alle 6 h genügen, nach einem Fehlschlag in 1 h noch einmal.
    let mut time_next = Instant::now();
    // Bis wann die KI nach einem Fehler pausiert (Schlüssel, Guthaben, Server).
    let mut ki_pause: Option<Instant> = None;
    // Einzelne Aufnahmen, die beim Hochladen oder bei der KI gescheitert sind.
    let (mut upload_retries, mut ki_retries) = (Retries::default(), Retries::default());
    loop {
        let first = match rx.recv_timeout(PERIOD) {
            Ok(cmd) => cmd,
            Err(RecvTimeoutError::Timeout) => Cmd::Wake,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let (mut setup, mut web, mut wake, mut sync) = (false, false, false, false);
        // Mehrere Weckrufe auf einmal zählen als einer.
        for cmd in std::iter::once(first).chain(rx.try_iter()) {
            match cmd {
                Cmd::Wake => wake = true,
                Cmd::Sync => sync = true,
                Cmd::Setup => setup = true,
                Cmd::Web => web = true,
            }
        }
        if setup {
            // Erneut setzen: Wer sofort noch einmal öffnet, dem hat der alte Lauf das Flag gelöscht.
            status.setup_active.store(true, Ordering::SeqCst);
            if recording.load(Ordering::SeqCst) {
                warn!("Einrichtung: Aufnahme läuft, kein Funk");
            } else {
                match crate::einrichtung::run(&mut wifi, nvs, status, recording) {
                    // Neues WLAN oder neuer Schlüssel: gleich benutzen.
                    Ok(()) => sync = true,
                    Err(err) => warn!("Einrichtung gescheitert: {err}"),
                }
            }
            // Auch nach einem Fehler: Das Einrichtungs-WLAN darf nicht stehen bleiben.
            let _ = wifi.stop();
            status.setup_ready.store(false, Ordering::SeqCst);
            status.setup_active.store(false, Ordering::SeqCst);
        }
        if web {
            status.web_active.store(true, Ordering::SeqCst);
            if recording.load(Ordering::SeqCst) {
                warn!("Web-Ansicht: Aufnahme läuft, kein Funk");
            } else if let Err(err) = crate::web::run(&mut wifi, settings, status, recording) {
                warn!("Web-Ansicht gescheitert: {err}");
            }
            // Auch nach einem Fehler: WLAN und Server dürfen nicht stehen bleiben.
            let _ = wifi.disconnect();
            let _ = wifi.stop();
            status.connected.store(false, Ordering::Relaxed);
            status.web_ready.store(false, Ordering::SeqCst);
            status.web_active.store(false, Ordering::SeqCst);
        }
        if sync {
            time_next = Instant::now();
            ki_pause = None;
        } else if !wake {
            continue;
        }
        let pending = pending_recordings();
        status.pending.store(
            u16::try_from(pending.len()).unwrap_or(u16::MAX),
            Ordering::Relaxed,
        );
        if recording.load(Ordering::SeqCst) {
            continue;
        }
        let host = host(settings);
        let ki_config = crate::ki::config(settings);
        // Wartende KI-Aufträge nur zählen, wenn ein Schlüssel da ist (Kartenzugriff sparen).
        let ki_ready = ki_pause.is_none_or(|t| Instant::now() >= t);
        let ki_todo = if ki_config.is_some() && ki_ready {
            ki_retries.due(crate::ki::pending(), Instant::now())
        } else {
            Vec::new()
        };
        let time_due = Instant::now() >= time_next;
        if host.is_none() && ki_todo.is_empty() && !time_due {
            if !pending.is_empty() {
                info!("Netz: kein Host eingerichtet (Konsole: host <url> <token>)");
            }
            continue;
        }
        if !connect(&mut wifi, settings, recording) {
            // Bricht eine Aufnahme ab, ist der Zeitabgleich beim nächsten Durchlauf noch fällig.
            if time_due && !recording.load(Ordering::SeqCst) {
                time_next = Instant::now() + TIME_RETRY;
            }
            continue;
        }
        status.connected.store(true, Ordering::Relaxed);
        if time_due && !recording.load(Ordering::SeqCst) {
            let ok = crate::uhr::sync_network_time(bus);
            time_next = Instant::now() + if ok { TIME_SYNC_PERIOD } else { TIME_RETRY };
        }
        if let Some(host) = &host {
            let mut left = pending.len();
            let mut failed_before = false;
            for json in upload_retries.due(pending, Instant::now()) {
                if recording.load(Ordering::SeqCst) {
                    info!("Netz: Aufnahme läuft, Upload unterbrochen");
                    break;
                }
                if status.service_wanted() {
                    info!("Netz: Einrichtung oder Web-Ansicht angefordert, Upload unterbrochen");
                    break;
                }
                match upload(host, &json) {
                    Ok(id) => {
                        left -= 1;
                        upload_retries.done(&json);
                        failed_before = false;
                        info!("Netz: {id} hochgeladen");
                    }
                    Err(Failure::Stop(why, _)) => {
                        warn!("Netz: Upload {json} gescheitert, Durchlauf beendet: {why}");
                        break;
                    }
                    Err(Failure::Retry(why) | Failure::Skip(why)) => {
                        if recording.load(Ordering::SeqCst) {
                            continue; // der Funk ist aus, die Aufnahme kann nichts dafür
                        }
                        let wait = upload_retries.failed(&json, Instant::now()).as_secs() / 60;
                        warn!(
                            "Netz: Upload {json} gescheitert, nächster Versuch in {wait} min: {why}"
                        );
                        // Wie bei der KI: Hängt der Host, ginge sonst der Ton aller Aufnahmen
                        // vergeblich hinaus.
                        if failed_before {
                            warn!("Netz: zwei Fehler in Folge, Upload beendet");
                            break;
                        }
                        failed_before = true;
                    }
                }
            }
            status
                .pending
                .store(u16::try_from(left).unwrap_or(u16::MAX), Ordering::Relaxed);
            if !recording.load(Ordering::SeqCst) {
                match load_manifest(host) {
                    Ok(true) => status.manifest_loaded.store(true, Ordering::SeqCst),
                    Ok(false) => {}
                    Err(err) => warn!("Netz: Manifest nicht geladen: {err}"),
                }
            }
        }
        if let Some(cfg) = &ki_config
            && !ki_todo.is_empty()
            && !recording.load(Ordering::SeqCst)
        {
            ki_pause = crate::ki::run(cfg, settings, &ki_todo, recording, status, &mut ki_retries)
                .map(|w| Instant::now() + w);
            // shortcut: Neue Einträge erscheinen erst beim nächsten Refresh; aufrüsten, wenn
            // das Gerät nach der Auswertung selbst neu zeichnen soll.
            if !recording.load(Ordering::SeqCst) {
                crate::daten::refresh();
            }
        }
        let _ = wifi.disconnect();
        let _ = wifi.stop();
        status.connected.store(false, Ordering::Relaxed);
    }
}

/// Host-Adresse und Token aus NVS.
struct Host {
    url: String,
    token: String,
}

pub(crate) fn get_str(settings: &EspNvs<NvsDefault>, key: &str) -> Option<String> {
    // 256 Byte: der NVS-Aufruf braucht Platz für das NUL, Werte sind bis 200 Zeichen lang.
    let mut buf = [0u8; 256];
    settings
        .get_str(key, &mut buf)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn host(settings: &EspNvs<NvsDefault>) -> Option<Host> {
    Some(Host {
        url: get_str(settings, "host_url")?
            .trim_end_matches('/')
            .to_owned(),
        token: get_str(settings, "host_token")?,
    })
}

/// Schaltet den Funk ein, falls er aus ist.
///
/// # Errors
///
/// Während einer Aufnahme bleibt der Funk aus und es gibt einen Fehler, ebenso wenn er nicht
/// startet.
pub(crate) fn start_radio(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    recording: &AtomicBool,
) -> Res<()> {
    let on = start_unless_recording(
        wifi,
        recording,
        |wifi| {
            if wifi.is_started()? {
                return Ok(());
            }
            // Nicht `BlockingWifi::start`: Schaltet `radio_off` den Funk währenddessen ab, wartet
            // es ohne Zeitgrenze und der Netz-Thread hängt.
            wifi.wifi_mut().start()?;
            wifi.wifi_wait_while(
                || Ok(!wifi.is_started()? && !recording.load(Ordering::SeqCst)),
                Some(RADIO_TIMEOUT),
            )
        },
        |wifi| {
            let _ = wifi.stop();
        },
    )?;
    ensure!(on, "Aufnahme läuft, kein Funk");
    Ok(())
}

/// Verbindet sich mit einem gespeicherten Netz: zuerst dem zuletzt genutzten, dann nach einem
/// Suchlauf den gefundenen nach Signalstärke, zuletzt den übrigen. Endet, sobald eine Aufnahme
/// beginnt.
pub(crate) fn connect(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    settings: &EspNvs<NvsDefault>,
    recording: &AtomicBool,
) -> bool {
    let saved: Vec<(u8, String)> = (1..=MAX_NETWORKS)
        .filter_map(|slot| Some((slot, get_str(settings, &format!("wlan{slot}_ssid"))?)))
        .collect();
    if saved.is_empty() {
        info!("Netz: kein WLAN eingerichtet (Konsole: wlan 1 <ssid>|<passwort>)");
        return false;
    }
    let last = settings.get_u8(LAST_NETWORK).ok().flatten();
    if let Some((slot, ssid)) = saved.iter().find(|(slot, _)| Some(*slot) == last)
        && try_network(wifi, settings, *slot, ssid, 2, recording)
    {
        return true;
    }
    let found = scan(wifi, recording).unwrap_or_else(|err| {
        warn!("Netz: Suchlauf gescheitert: {err}");
        Vec::new()
    });
    let found: Vec<(&str, i8)> = found
        .iter()
        .map(|ap| (ap.ssid.as_str(), ap.signal_strength))
        .collect();
    let mut networks: Vec<Network<'_>> = saved
        .iter()
        .map(|(slot, ssid)| Network {
            slot: *slot,
            ssid,
            signal: None,
        })
        .collect();
    rank(&mut networks, &found);
    for n in &networks {
        if try_network(wifi, settings, n.slot, n.ssid, n.tries(last), recording) {
            return true;
        }
    }
    if recording.load(Ordering::SeqCst) {
        info!("Netz: Aufnahme läuft, WLAN-Suche abgebrochen");
    }
    let _ = wifi.stop();
    false
}

/// Sucht erreichbare Netze.
fn scan(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    recording: &AtomicBool,
) -> Res<Vec<AccessPointInfo>> {
    // Ohne Ziel, aber als Station: Nach dem Einrichtungs-WLAN stünde der Funk sonst auf Access Point.
    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        auth_method: AuthMethod::None,
        ..Default::default()
    }))?;
    start_radio(wifi, recording)?;
    wifi.wifi_mut().start_scan(&ScanConfig::default(), false)?;
    wifi.wifi_wait_while(
        || Ok(!wifi.wifi().is_scan_done()? && !recording.load(Ordering::SeqCst)),
        Some(RADIO_TIMEOUT),
    )?;
    Ok(wifi.wifi_mut().get_scan_result()?)
}

/// Verbindet sich in höchstens `tries` Versuchen mit dem Netz auf Platz `slot` und merkt ihn sich.
fn try_network(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    settings: &EspNvs<NvsDefault>,
    slot: u8,
    ssid: &str,
    tries: u8,
    recording: &AtomicBool,
) -> bool {
    let pass = get_str(settings, &format!("wlan{slot}_pass")).unwrap_or_default();
    let (Ok(ssid_h), Ok(pass_h)) = (ssid.try_into(), pass.as_str().try_into()) else {
        warn!("Netz: Eintrag {slot} zu lang");
        return false;
    };
    let config = Configuration::Client(ClientConfiguration {
        ssid: ssid_h,
        password: pass_h,
        auth_method: if pass.is_empty() {
            AuthMethod::None
        } else {
            AuthMethod::WPA2Personal
        },
        ..Default::default()
    });
    // Zwei Versuche: Handy-Hotspots antworten dem ersten Suchlauf oft nicht (am Board
    // gemessen 20.12.2026: ein Netz, vier Versuche, zwei ohne Treffer).
    for try_no in 1..=tries {
        if recording.load(Ordering::SeqCst) {
            return false;
        }
        let mut attempt = || -> Res<()> {
            wifi.set_configuration(&config)?;
            start_radio(wifi, recording)?;
            wifi.connect()?;
            wifi.wait_netif_up()?;
            Ok(())
        };
        match attempt() {
            Ok(()) => {
                info!("Netz: verbunden mit Netz {slot}");
                if settings.get_u8(LAST_NETWORK).ok().flatten() != Some(slot)
                    && let Err(err) = settings.set_u8(LAST_NETWORK, slot)
                {
                    warn!("Netz: zuletzt genutztes Netz nicht gemerkt: {err}");
                }
                return true;
            }
            Err(err) => {
                warn!("Netz: Netz {slot} nicht erreichbar (Versuch {try_no}): {err}");
                let _ = wifi.disconnect();
            }
        }
    }
    false
}

/// Alle beendeten Aufnahmen mit `"sync": "wartet"` (Pfade der JSON), älteste zuerst.
fn pending_recordings() -> Vec<String> {
    let mut out = Vec::new();
    let Ok(days) = fs::read_dir(format!("{MOUNT_POINT}{ROOT}/aufnahmen")) else {
        return out;
    };
    for day in days.flatten() {
        let Ok(files) = fs::read_dir(day.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path().to_string_lossy().into_owned();
            if path.ends_with(".json")
                && fs::read_to_string(&path)
                    .is_ok_and(|j| j.contains("\"sync\": \"wartet\"") && !j.contains(UNFINISHED))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Ein PUT an den Host. Kommt keine Verbindung zustande, trifft das alle Aufnahmen
/// (`Failure::Stop`), alles danach (Datei, Abbruch, Ablehnung) nur diese (`Failure::Retry`).
fn put(
    host: &Host,
    path: &str,
    content_type: &str,
    len: u64,
    body: &mut dyn FnMut(&mut EspHttpConnection) -> Res<()>,
) -> Result<(), Failure> {
    let net = |e| Failure::Stop(format!("Netz: {e}"), RETRY_WAIT);
    let lost = |e| Failure::Retry(format!("Verbindung: {e}"));
    let mut conn = EspHttpConnection::new(&HttpConfig {
        timeout: Some(Duration::from_secs(30)),
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    })
    .map_err(net)?;
    let auth = format!("Bearer {}", host.token);
    let len = len.to_string();
    conn.initiate_request(
        Method::Put,
        &format!("{}{path}", host.url),
        &[
            ("Authorization", auth.as_str()),
            ("Content-Type", content_type),
            ("Content-Length", len.as_str()),
        ],
    )
    .map_err(net)?;
    body(&mut conn).map_err(|e| Failure::Retry(format!("Senden: {e}")))?;
    conn.initiate_response().map_err(lost)?;
    check_upload(conn.status())
}

/// Lädt eine Aufnahme hoch und markiert sie danach als bestätigt.
fn upload(host: &Host, json_path: &str) -> Result<String, Failure> {
    let card = |e: std::io::Error| Failure::Retry(format!("Datei: {e}"));
    let json = fs::read_to_string(json_path).map_err(card)?;
    let stem = json_path.trim_end_matches(".json");
    let id = stem.rsplit('/').next().unwrap_or(stem).to_owned();
    put(
        host,
        &format!("/v1/recordings/{id}/meta"),
        "application/json",
        json.len() as u64,
        &mut |c| {
            c.write_all(json.as_bytes())?;
            Ok(())
        },
    )?;
    let mut file = File::open(format!("{stem}.wav")).map_err(card)?;
    let len = file.metadata().map_err(card)?.len();
    let mut buf = vec![0u8; CHUNK];
    put(
        host,
        &format!("/v1/recordings/{id}/audio"),
        "audio/wav",
        len,
        &mut |c| {
            loop {
                let n = file.read(&mut buf)?;
                if n == 0 {
                    return Ok(());
                }
                c.write_all(&buf[..n])?;
            }
        },
    )?;
    // Der Host legt das WAV erst nach vollständigem Empfang ab: 201 ist die Bestätigung.
    crate::sd::replace(
        json_path,
        json.replace("\"sync\": \"wartet\"", "\"sync\": \"bestaetigt\"")
            .as_bytes(),
    )
    .map_err(card)?;
    Ok(id)
}

/// Holt `GET /v1/manifest` und legt es auf die Karte, wenn es gültig ist. `false`, wenn dort
/// schon dasselbe steht: Jedes Neuladen kostet dauerhaft Speicher ([`crate::plugins::load`]).
fn load_manifest(host: &Host) -> Res<bool> {
    let mut conn = EspHttpConnection::new(&HttpConfig {
        timeout: Some(Duration::from_secs(15)),
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    })?;
    let auth = format!("Bearer {}", host.token);
    conn.initiate_request(
        Method::Get,
        &format!("{}/v1/manifest", host.url),
        &[("Authorization", auth.as_str())],
    )?;
    conn.initiate_response()?;
    let status = conn.status();
    ensure!(status == 200, "Host antwortet {status}");
    let mut body = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        let n = conn.read(&mut buf)?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&buf[..n]);
        ensure!(body.len() <= MAX_MANIFEST, "Manifest zu groß");
    }
    let text = std::str::from_utf8(&body)?;
    let manifest = Manifest::parse(text).map_err(|e| format!("Manifest ungültig: {e:?}"))?;
    let count = manifest.plugins().len();
    let path = format!("{MOUNT_POINT}{ROOT}/manifest.json");
    if fs::read_to_string(&path).is_ok_and(|old| old == text) {
        return Ok(false);
    }
    crate::sd::replace(&path, text.as_bytes())?;
    info!("Netz: Manifest mit {count} Plugins geladen");
    Ok(true)
}

/// Konsolenbefehle `wlan` und `host`; `true`, wenn die Zeile einer davon war.
/// Werte erscheinen nie im Log.
pub fn console(line: &str, settings: &EspNvs<NvsDefault>) -> bool {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("wlan ") {
        let (slot, value) = rest.split_once(' ').unwrap_or((rest, ""));
        let Some(slot) = slot
            .parse::<u8>()
            .ok()
            .filter(|s| (1..=MAX_NETWORKS).contains(s))
        else {
            warn!("Konsole: wlan <1-{MAX_NETWORKS}> <ssid>|<passwort>");
            return true;
        };
        let (ssid_key, pass_key) = (format!("wlan{slot}_ssid"), format!("wlan{slot}_pass"));
        let result = if value.trim() == "-" {
            settings
                .remove(&ssid_key)
                .and(settings.remove(&pass_key))
                .map(|_| "gelöscht")
        } else {
            let (ssid, pass) = value.split_once('|').unwrap_or((value, ""));
            if ssid.is_empty() || ssid.len() > 32 || pass.len() > 64 {
                warn!("Konsole: SSID 1 bis 32 Zeichen, Passwort höchstens 64");
                return true;
            }
            settings
                .set_str(&ssid_key, ssid)
                .and(settings.set_str(&pass_key, pass))
                .map(|()| "gespeichert")
        };
        match result {
            Ok(what) => info!("Konsole: WLAN {slot} {what}"),
            Err(err) => warn!("Konsole: WLAN {slot} nicht gespeichert: {err}"),
        }
        return true;
    }
    if line == "schluessel -" {
        match settings
            .remove("openai_key")
            .and(settings.remove("datenschutz_ok"))
        {
            Ok(_) => info!("Konsole: OpenAI-Schlüssel gelöscht"),
            Err(err) => warn!("Konsole: Schlüssel nicht gelöscht: {err}"),
        }
        return true;
    }
    if let Some(rest) = line.strip_prefix("host ") {
        let Some((url, token)) = rest.trim().split_once(' ') else {
            warn!("Konsole: host <url> <token>");
            return true;
        };
        if !url.starts_with("http://") && !url.starts_with("https://") {
            warn!("Konsole: Host-Adresse beginnt mit http:// oder https://");
            return true;
        }
        match settings
            .set_str("host_url", url)
            .and(settings.set_str("host_token", token.trim()))
        {
            Ok(()) => info!("Konsole: Host gespeichert ({url})"),
            Err(err) => warn!("Konsole: Host nicht gespeichert: {err}"),
        }
        return true;
    }
    false
}
