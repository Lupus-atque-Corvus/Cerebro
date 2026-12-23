//! Anzeige-Task (Spezifikation 2.3, Auftrag Display Teil 2, Meilenstein F4).
//!
//! Der Task gehört dem Panel. Andere Tasks geben nur den neuesten Stand ab
//! ([`Anzeige::submit`]); der Task zeichnet ihn selbst. Zwischenstände werden
//! überschrieben, es gibt keine Warteschlange. Ob und wie aufgefrischt wird, entscheidet der `RefreshPlanner`
//! aus `cerebro-core`. Standard ist das Panel GDEY029T94 (`BwPanel`); das alte Farbpanel
//! (`GPanel`) fällt mit Rev K weg, sobald das neue Panel am Board läuft.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cerebro_core::ui::data::{
    Controller, Date, Header, Info, PowerSwitch, Settings, SetupAccess, Time, UiData, WebAccess,
};
use cerebro_core::ui::display::{
    Capabilities, Display, IDLE_MIN_INTERVAL_MS, Plan, RefreshPlanner,
};
use cerebro_core::ui::framebuffer::{Area, BYTES, Framebuffer};
use cerebro_core::ui::render::render_screen;
use cerebro_core::ui::state::Screen;
use cerebro_epd::bw::BwPanel;
use cerebro_epd::{Epd, FRAME_BYTES, GPanel};
use esp_idf_svc::hal::gpio::{Gpio6, Gpio8, Gpio9, Gpio10, Gpio11, Gpio12, Gpio13};
use esp_idf_svc::hal::spi::SPI2;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use esp_idf_svc::sys::{self, EspError};
use log::{error, info, warn};

use crate::bus::{self, Bus};
use crate::daten::Snapshot;
use crate::epd_hw::{self, EpdPort, centi, read_temperature};

/// Wartezeit nach einem Fehler, bevor der Task das Panel erneut anspricht.
const RETRY_AFTER: Duration = Duration::from_secs(600);

/// Stapel des Tasks. 16 KB liefen über (gemessen 17.12.2026): Puffer mit je 5 KB liegen mehrfach auf dem Stapel.
const STACK_BYTES: usize = 48 * 1024;

/// Kennung für gültige Daten in `LAST_REFRESH`.
const LAST_REFRESH_MAGIC: u32 = 0xE9D1_5B1A;

/// Zeitpunkt des letzten Refreshs im RTC-Speicher, damit auch ein Reset
/// (etwa das Öffnen des COM-Ports) die 180 s im Ruhezustand nicht umgeht.
#[repr(C)]
#[derive(Clone, Copy)]
struct LastRefresh {
    magic: u32,
    /// Sekunden seit 1970 laut Systemzeit, die ein Software-Reset übersteht.
    unix_s: u64,
}

#[unsafe(link_section = ".rtc_noinit")]
static mut LAST_REFRESH: LastRefresh = LastRefresh {
    magic: 0,
    unix_s: 0,
};

/// Was die Anzeige zeigen soll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    /// Bildschirm der Oberfläche (`Request::screen`).
    Screen,
    /// Bild von der SD-Karte (`sd::IMAGE_PATH`); fehlt es, erscheint die Statusseite.
    Image,
}

/// Auftrag an den Task. Klein gehalten: Der Haupttask hat nur 8 KB Stapel, ein
/// Puffer mit 5 KB samt Kopien läuft dort über (gemessen 17.12.2026). Gezeichnet
/// wird deshalb im Anzeige-Task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    /// Inhalt.
    pub content: Content,
    /// Bildschirm der Oberfläche, gezeichnet bei `Content::Screen` und als Ersatz für ein fehlendes Bild.
    pub screen: Screen,
    /// Freier Heap in KB für die Statusseite.
    pub free_heap_kb: u32,
    /// Akkustand für die Kopfzeile, `None` ohne Akku.
    pub battery_percent: Option<u8>,
    /// Anzeige um 180° drehen.
    pub rotate_180: bool,
    /// Einschaltlogik (Einstellungsseite).
    pub power_switch: PowerSwitch,
    /// Ansagen im Menü (Einstellungsseite).
    pub announcements: bool,
    /// Gewählter Display-Controller (Einstellungsseite); das Panel wählt der Task beim Start.
    pub controller: Controller,
    /// Wartende Aufnahmen (Kopfzeile).
    pub pending: u16,
    /// Plugins aus dem Manifest (F7).
    pub plugins: &'static [cerebro_core::ui::data::Plugin<'static>],
    /// Index des Standard-Plugins.
    pub default_plugin: usize,
    /// Das Gerät wird gerade bedient, dann gilt die 180-s-Grenze nicht.
    pub active: bool,
    /// Zugang zum Einrichtungs-WLAN, solange es läuft.
    pub setup: Option<SetupAccess<'static>>,
    /// Zugang zur Web-Ansicht, solange der Server läuft.
    pub web: Option<WebAccess<'static>>,
}

struct Shared {
    latest: Mutex<Option<Request>>,
    changed: Condvar,
    /// Ein Auftrag wird gerade bearbeitet, vielleicht mit einem Refresh.
    busy: AtomicBool,
    /// Einträge, aus denen das Bild auf dem Panel entstand.
    visible: Mutex<Option<Arc<Snapshot>>>,
}

/// Handle auf den Anzeige-Task.
pub struct Anzeige {
    shared: Arc<Shared>,
}

impl Anzeige {
    /// Startet den Task. Panel und Sensor werden im Task eingerichtet.
    ///
    /// # Errors
    ///
    /// Wenn der Task nicht startet.
    pub fn spawn(
        spi2: SPI2<'static>,
        bus: Bus,
        epd: (
            Gpio6<'static>,
            Gpio8<'static>,
            Gpio9<'static>,
            Gpio10<'static>,
            Gpio11<'static>,
            Gpio12<'static>,
            Gpio13<'static>,
        ),
        nvs: EspDefaultNvsPartition,
        controller: Controller,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared {
            latest: Mutex::new(None),
            changed: Condvar::new(),
            busy: AtomicBool::new(false),
            visible: Mutex::new(None),
        });
        let task_shared = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("anzeige".into())
            .stack_size(STACK_BYTES)
            .spawn(move || {
                if let Err(err) = task(&task_shared, spi2, &bus, epd, nvs, controller) {
                    error!("Anzeige-Task beendet: {err}");
                }
            })?;
        Ok(Self { shared })
    }

    /// Ob das Panel schon den Stand `snap` zeigt. Vorher träfe eine Auswahl in der Liste
    /// vielleicht einen anderen Eintrag, als der Nutzer sieht.
    pub fn shows(&self, snap: &Arc<Snapshot>) -> bool {
        self.shared
            .visible
            .lock()
            .is_ok_and(|v| v.as_ref().is_some_and(|v| Arc::ptr_eq(v, snap)))
    }

    /// Wartet, bis kein Refresh mehr läuft, höchstens `timeout`; danach nimmt der
    /// Task keine Aufträge mehr an. Vor dem Herunterfahren aufrufen.
    pub fn stop(&self, timeout: Duration) {
        if let Ok(mut latest) = self.shared.latest.lock() {
            *latest = None;
        }
        let until = Instant::now() + timeout;
        while self.shared.busy.load(Ordering::SeqCst) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Gibt den neuesten Auftrag ab und ersetzt einen noch nicht gezeigten.
    pub fn submit(&self, request: Request) {
        if let Ok(mut latest) = self.shared.latest.lock() {
            // Ein noch nicht gezeigter Auftrag aus der Bedienung behält „aktiv“, auch wenn
            // der 60-s-Auftrag ihn ersetzt; sonst griffe die 180-s-Grenze für die Eingabe.
            let was_active = latest.is_some_and(|old| old.active);
            *latest = Some(Request {
                active: request.active || was_active,
                ..request
            });
            self.shared.changed.notify_one();
        }
    }
}

fn task(
    shared: &Shared,
    spi2: SPI2<'static>,
    bus: &Bus,
    epd: (
        Gpio6<'static>,
        Gpio8<'static>,
        Gpio9<'static>,
        Gpio10<'static>,
        Gpio11<'static>,
        Gpio12<'static>,
        Gpio13<'static>,
    ),
    nvs: EspDefaultNvsPartition,
    controller: Controller,
) -> Result<(), EspError> {
    let port = epd_hw::open_port(spi2, epd)?;
    let nvs = EspNvs::new(nvs, "epd", true)?;
    let count = nvs.get_u32("refreshes")?.unwrap_or(0);
    info!("Anzeige: bisher {count} Refreshs in NVS");

    bus::with(bus, |i2c| {
        crate::uhr::init(i2c);
        // Systemzeit für TLS (Zertifikatsprüfung) und die Monatszähler; vor dem ersten Refresh,
        // damit die Sperre zwischen Refreshs nie über einen Zeitsprung rechnet.
        match crate::uhr::read(i2c) {
            Some(now) => crate::ki::set_system_clock(&now),
            None => warn!("Uhr: nicht lesbar, Systemzeit bleibt ungestellt"),
        }
    });
    // „Stand“: Zeit des letzten Refreshs mit geändertem Inhalt, keine laufende Uhr.
    let mut stand: Option<Time> = None;
    let mut last_today: Option<Date> = None;
    let mut buf = vec![0u8; FRAME_BYTES];
    let mut bw_new = vec![0u8; BYTES];
    let mut bw_old = vec![0u8; BYTES];
    let mut panel = match controller {
        Controller::Ssd1680 => {
            info!("Anzeige: GDEY029T94 (SSD1680, Treiber ungetestet am Panel)");
            Panel::Bw(BwPanel::new(port, &mut bw_new, &mut bw_old))
        }
        Controller::Ssd2681 | Controller::Jd79660 => {
            info!("Anzeige: altes Farbpanel (SSD2681), zeigt nur einen Ausschnitt");
            Panel::G(GPanel::new(Epd::new(port), &mut buf))
        }
    };
    let mut planner = RefreshPlanner::new(count);
    let start = Instant::now();
    let now_ms = || u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    // Der Planer kennt den Refresh vor dem Reset nicht: Erst warten, falls der zu kurz her ist.
    // Wie sonst im Ruhezustand gilt das nicht, wenn jemand das Gerät bedient.
    let idle_until_ms = remaining_idle_ms();
    if idle_until_ms > 0 {
        warn!(
            "Anzeige: letzter Refresh vor dem Reset, erstes Bild in {} s oder bei Tastendruck",
            idle_until_ms / 1000
        );
    }
    // Nach einem Fehler des Panels, auch bei Bedienung.
    let mut blocked_until_ms = 0;

    loop {
        shared.busy.store(false, Ordering::SeqCst);
        let request = {
            let guard = shared.latest.lock().map_err(|_| poisoned())?;
            let mut guard = shared
                .changed
                .wait_while(guard, |latest| latest.is_none())
                .map_err(|_| poisoned())?;
            // Noch unter der Sperre: Zwischen Entnahme und Refresh sähe `stop` sonst „frei“.
            shared.busy.store(true, Ordering::SeqCst);
            guard.take().ok_or_else(poisoned)?
        };
        let clock = bus::with(bus, crate::uhr::read);
        if clock.is_none() {
            warn!("Anzeige: Uhr nicht lesbar");
        }
        // Fällt eine Lesung aus, bleibt das zuletzt gelesene Datum stehen, sonst änderte sich das Bild.
        let today = clock.map(|dt| dt.date).or(last_today);
        last_today = today;
        let snap = crate::daten::snapshot();
        let time = clock.map(|dt| dt.time).or(stand);
        let mut frame = frame_for(&request, &snap, stand, today, time);
        let active = request.active;
        let now = now_ms();
        if now < blocked_until_ms || (!active && now < idle_until_ms) {
            continue;
        }
        // Ein einzelner Lesefehler soll das Bild nicht kosten.
        let temp = (0..3).find_map(|_| bus::with(bus, read_temperature));
        panel.set_temperature(temp);
        let mut plan = planner.plan(&frame, now, active, panel.capabilities());
        // Ändert sich der Inhalt, wird er mit der aktuellen Zeit gezeigt.
        let new_stand = if plan == Plan::Wait {
            stand
        } else {
            clock.map(|dt| dt.time).or(stand)
        };
        if new_stand != stand {
            frame = frame_for(&request, &snap, new_stand, today, time);
            plan = planner.plan(&frame, now, active, panel.capabilities());
        }
        let area = match plan {
            Plan::Wait => {
                if planner.shows(&frame) {
                    set_visible(shared, snap);
                }
                continue;
            }
            Plan::Full => None,
            Plan::Partial(area) => Some(area),
        };
        info!(
            "Anzeige: Refresh {} bei {} °C",
            planner.count() + 1,
            temp.map_or("?".to_owned(), centi)
        );
        let t0 = Instant::now();
        match panel.show(&frame, area) {
            Ok(()) => {
                set_visible(shared, snap);
                planner.mark_shown(&frame, plan, now_ms());
                stand = new_stand;
                remember_refresh();
                if let Err(err) = nvs.set_u32("refreshes", planner.count()) {
                    warn!("Anzeige: Zähler nicht gespeichert: {err}");
                }
                info!(
                    "Anzeige: fertig nach {} ms, Stapelreserve {} B",
                    t0.elapsed().as_millis(),
                    crate::stack_reserve()
                );
            }
            Err(err) => {
                error!(
                    "Anzeige: Refresh fehlgeschlagen ({err}), nächster Versuch in {} s",
                    RETRY_AFTER.as_secs()
                );
                planner.forget();
                blocked_until_ms =
                    now_ms() + u64::try_from(RETRY_AFTER.as_millis()).unwrap_or(u64::MAX);
            }
        }
    }
}

fn set_visible(shared: &Shared, snap: Arc<Snapshot>) {
    if let Ok(mut visible) = shared.visible.lock() {
        *visible = Some(snap);
    }
}

/// Das gewählte Panel; beide hängen am selben Port und nehmen dieselben Aufträge.
enum Panel<'a> {
    G(GPanel<'a, EpdPort<'static>>),
    Bw(BwPanel<'a, EpdPort<'static>>),
}

impl Panel<'_> {
    fn set_temperature(&mut self, temp_centi: Option<i32>) {
        match self {
            Self::G(p) => p.set_temperature(temp_centi),
            Self::Bw(p) => p.set_temperature(temp_centi),
        }
    }

    fn capabilities(&self) -> Capabilities {
        match self {
            Self::G(p) => p.capabilities(),
            Self::Bw(p) => p.capabilities(),
        }
    }

    fn show(&mut self, frame: &Framebuffer, area: Option<Area>) -> Result<(), String> {
        match self {
            Self::G(p) => p.show(frame, area).map_err(|e| format!("{e:?}")),
            Self::Bw(p) => p.show(frame, area).map_err(|e| format!("{e:?}")),
        }
    }
}

fn poisoned() -> EspError {
    EspError::from_infallible::<{ sys::ESP_FAIL }>()
}

fn unix_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Hält den Zeitpunkt des Refreshs im RTC-Speicher fest.
fn remember_refresh() {
    let record = LastRefresh {
        magic: LAST_REFRESH_MAGIC,
        unix_s: unix_s(),
    };
    // SAFETY: Nur der Anzeige-Task greift auf LAST_REFRESH zu.
    unsafe { core::ptr::write_volatile(&raw mut LAST_REFRESH, record) };
}

/// Restliche Sperrzeit in ms nach einem Reset. Ist die Systemzeit zurückgesetzt
/// (Zeit kleiner als beim letzten Refresh), gilt vorsichtig die volle Frist.
fn remaining_idle_ms() -> u64 {
    // SAFETY: Nur der Anzeige-Task greift auf LAST_REFRESH zu, und erst nach dem Start.
    let record = unsafe { core::ptr::read_volatile(&raw const LAST_REFRESH) };
    if record.magic != LAST_REFRESH_MAGIC {
        return 0;
    }
    let now = unix_s();
    let elapsed_ms = if now >= record.unix_s {
        (now - record.unix_s) * 1000
    } else {
        0
    };
    IDLE_MIN_INTERVAL_MS.saturating_sub(elapsed_ms)
}

/// `stand` steht in der Fußzeile, `now` entscheidet, welcher Eintrag der nächste ist.
fn frame_for(
    request: &Request,
    snap: &Snapshot,
    stand: Option<Time>,
    today: Option<Date>,
    now: Option<Time>,
) -> Framebuffer {
    if request.content == Content::Image {
        match load_image(request.rotate_180) {
            Ok(frame) => return frame,
            Err(err) => warn!("Anzeige: Bild nicht lesbar ({err}), zeige Statusseite"),
        }
    }
    screen_frame(request, snap, stand, today, now)
}

fn load_image(rotate_180: bool) -> Result<Framebuffer, String> {
    let data = std::fs::read(crate::sd::IMAGE_PATH).map_err(|err| err.to_string())?;
    Framebuffer::from_pbm(&data, rotate_180).map_err(|err| format!("{err:?}"))
}

/// Daten für die Oberfläche; Aufgaben und Termine kommen aus den Einordnungen auf der Karte, das Briefing bleibt leer.
pub fn ui_data<'a>(
    request: &Request,
    view: &'a crate::daten::View<'a>,
    header: Header,
    today: Option<Date>,
) -> UiData<'a> {
    UiData {
        header,
        today,
        next: view.next,
        briefing: "",
        plugins: request.plugins,
        default_plugin: request.default_plugin,
        tasks: &view.tasks,
        settings: Settings {
            rotate_180: request.rotate_180,
            power_switch: request.power_switch,
            announcements: request.announcements,
            controller: request.controller,
        },
        info: Info {
            firmware: env!("CARGO_PKG_VERSION"),
            free_heap_kb: request.free_heap_kb,
            ip: None,
            host: None,
            setup: request.setup,
            web: request.web,
        },
    }
}

/// Kopfzeile ohne Inhalt, für Aufrufe, die nur den Zustandsautomaten brauchen.
pub const fn blank_header() -> Header {
    Header {
        battery_percent: None,
        wifi: false,
        pending: 0,
        stand: None,
    }
}

fn screen_frame(
    request: &Request,
    snap: &Snapshot,
    stand: Option<Time>,
    today: Option<Date>,
    now: Option<Time>,
) -> Framebuffer {
    let header = Header {
        battery_percent: request.battery_percent,
        // shortcut: WLAN ist nur kurz zum Senden an; ein Symbol dafür kostete je zwei Refreshs.
        wifi: false,
        pending: request.pending,
        stand,
    };
    let view = crate::daten::view(snap, today, now);
    let data = ui_data(request, &view, header, today);
    let mut frame = Framebuffer::new(data.settings.rotate_180);
    // Der Framebuffer meldet keine Zeichenfehler (Infallible).
    let _ = render_screen(request.screen, &data, &mut frame);
    frame
}
