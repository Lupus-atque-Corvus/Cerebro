//! Beispielszenen der Oberfläche für die Vorschau und die Snapshot-Tests.
//!
//! Jede Szene ist ein Bildschirm mit Beispieldaten. `main.rs` schreibt sie als
//! PNG nach `docs/software/ui/`, `tests/snapshots.rs` vergleicht die
//! gerenderten Puffer mit den eingecheckten PBM-Dateien.

use std::io;
use std::path::Path;

use cerebro_core::ui::data::{
    Controller, Date, Header, Info, NextItem, NextKind, Plugin, PowerSwitch, Settings, SetupAccess,
    Task, Time, UiData, WebAccess,
};
use cerebro_core::ui::framebuffer::{Framebuffer, HEIGHT, WIDTH};
use cerebro_core::ui::render::render_screen;
use cerebro_core::ui::state::{ErrorKind, MessageKind, Screen};

/// Plugins wie aus einem Manifest; sieben Plugins plus sechs feste Einträge
/// ergeben zwei Menüseiten.
pub const PLUGINS: [Plugin<'static>; 7] = [
    Plugin { name: "Auto" },
    Plugin {
        name: "Einkaufsliste",
    },
    Plugin {
        name: "Trainingslog",
    },
    Plugin { name: "Tagebuch" },
    Plugin {
        name: "Idee für Projekt Gewächshaus",
    },
    Plugin {
        name: "Gesprächsnotiz",
    },
    Plugin { name: "Zitat" },
];

/// Aufgaben vom Host.
pub const TASKS: [Task<'static>; 9] = [
    Task {
        text: "Zahnarzt Termin bestätigen",
        due: Some(Date::new(2026, 12, 14)),
    },
    Task {
        text: "Milch und Äpfel kaufen",
        due: None,
    },
    Task {
        text: "Steuererklärung Belege sortieren",
        due: Some(Date::new(2026, 12, 31)),
    },
    Task {
        text: "Fahrrad zur Werkstatt",
        due: None,
    },
    Task {
        text: "Geschenk für Oma",
        due: Some(Date::new(2026, 12, 20)),
    },
    Task {
        text: "Heizung entlüften",
        due: None,
    },
    Task {
        text: "Rückruf Herr Müller",
        due: Some(Date::new(2026, 12, 15)),
    },
    Task {
        text: "Lötstation aufräumen",
        due: None,
    },
    Task {
        text: "Größe der Akkus messen",
        due: None,
    },
];

/// Typische Daten am Vormittag.
#[must_use]
pub fn sample_data() -> UiData<'static> {
    UiData {
        header: Header {
            battery_percent: Some(76),
            wifi: true,
            pending: 3,
            stand: Some(Time::new(7, 5)),
        },
        today: Some(Date::new(2026, 12, 12)),
        next: Some(NextItem {
            kind: NextKind::Appointment,
            date: Some(Date::new(2026, 12, 12)),
            time: Some(Time::new(14, 30)),
            text: "Zahnarzt Dr. Weber, Bahnhofstraße 12",
        }),
        briefing: "Drei Termine heute, der erste um 14:30. Zwei Aufgaben sind fällig. \
                   Morgen früh Frost, Fahrrad bleibt stehen. Im Labor wartet die \
                   Lieferung vom Montag.",
        plugins: &PLUGINS,
        default_plugin: 0,
        tasks: &TASKS,
        settings: Settings {
            rotate_180: false,
            power_switch: PowerSwitch::Button,
            announcements: false,
            controller: Controller::Ssd1680,
        },
        info: Info {
            firmware: "0.1.0 (F0)",
            free_heap_kb: 142,
            ip: Some("192.168.178.42"),
            host: Some("192.168.178.20:8080"),
            setup: None,
            web: None,
        },
    }
}

/// Daten direkt nach dem ersten Einschalten: Uhr nicht gestellt, nichts vom Host.
#[must_use]
pub fn empty_data() -> UiData<'static> {
    let mut data = sample_data();
    data.header = Header {
        battery_percent: None,
        wifi: false,
        pending: 0,
        stand: None,
    };
    data.today = None;
    data.next = None;
    data.briefing = "";
    data.tasks = &[];
    data.info.ip = None;
    data.info.host = None;
    data
}

/// Ein Bildschirm mit Daten.
pub struct Scene {
    /// Dateiname ohne Endung.
    pub name: &'static str,
    /// Beschreibung für die Übersicht.
    pub title: &'static str,
    /// Bildschirm.
    pub screen: Screen,
    /// Daten.
    pub data: UiData<'static>,
    /// Um 180° gedreht rendern.
    pub rotate_180: bool,
}

/// Alle Szenen der Vorschau.
#[must_use]
pub fn scenes() -> Vec<Scene> {
    let d = sample_data();
    let mut settings_on = d;
    settings_on.settings = Settings {
        rotate_180: true,
        power_switch: PowerSwitch::Slider,
        announcements: true,
        controller: Controller::Ssd2681,
    };
    let scene = |name, title, screen, data| Scene {
        name,
        title,
        screen,
        data,
        rotate_180: false,
    };
    vec![
        scene("01-start", "Start", Screen::Start, d),
        scene(
            "02-start-leer",
            "Start nach dem ersten Einschalten (keine Uhrzeit, keine Daten)",
            Screen::Start,
            empty_data(),
        ),
        scene("03-menue", "Menü, Seite 1", Screen::Menu { selected: 1 }, d),
        scene(
            "04-menue-seite-2",
            "Menü, Seite 2 mit den festen Einträgen",
            Screen::Menu { selected: 8 },
            d,
        ),
        scene(
            "05-aufnahme",
            "Aufnahme läuft (einmal gezeichnet, kein Zähler)",
            Screen::Recording {
                plugin: 1,
                started: Time::new(9, 41),
                paused: false,
                markers: 0,
            },
            d,
        ),
        scene(
            "06-aufnahme-pause",
            "Aufnahme pausiert",
            Screen::Recording {
                plugin: 1,
                started: Time::new(9, 41),
                paused: true,
                markers: 2,
            },
            d,
        ),
        scene(
            "07-gespeichert",
            "Meldung: gespeichert",
            Screen::Message(MessageKind::Saved),
            d,
        ),
        scene(
            "08-fehler",
            "Meldung: Fehler (keine Karte)",
            Screen::Message(MessageKind::Error(ErrorKind::NoCard)),
            d,
        ),
        scene(
            "09-sync",
            "Meldung: Synchronisierung gestartet",
            Screen::Message(MessageKind::SyncStarted),
            d,
        ),
        scene(
            "10-wlan",
            "Meldung: WLAN-Einrichtung",
            Screen::Message(MessageKind::WifiSetup),
            d,
        ),
        scene(
            "11-aufgaben",
            "Aufgaben vom Host",
            Screen::Tasks { selected: 2 },
            d,
        ),
        scene(
            "12-aufgaben-leer",
            "Aufgaben, Liste leer",
            Screen::Tasks { selected: 0 },
            {
                let mut none = d;
                none.tasks = &[];
                none
            },
        ),
        scene(
            "13-einstellungen",
            "Einstellungen (Standardwerte)",
            Screen::Settings { selected: 0 },
            d,
        ),
        scene(
            "14-einstellungen-geaendert",
            "Einstellungen geändert",
            Screen::Settings { selected: 2 },
            settings_on,
        ),
        scene("15-info", "Info", Screen::Info, d),
        Scene {
            name: "16-start-gedreht",
            title: "Start, Anzeige um 180° gedreht (so liegt der Puffer im Panel)",
            screen: Screen::Start,
            data: d,
            rotate_180: true,
        },
        scene(
            "17-wlan-zugang",
            "Meldung: WLAN-Einrichtung mit Zugangsdaten",
            Screen::Message(MessageKind::WifiSetup),
            {
                let mut access = d;
                access.info.setup = Some(SetupAccess {
                    ssid: "Cerebro-0D25",
                    password: "xbwhfcxk72",
                });
                access
            },
        ),
        scene(
            "18-web-zugang",
            "Meldung: Web-Ansicht mit Adresse und PIN",
            Screen::Message(MessageKind::WebView),
            {
                let mut access = d;
                access.info.web = Some(WebAccess {
                    host: "cerebro.local",
                    ip: "192.168.178.42",
                    pin: "042917",
                });
                access
            },
        ),
        scene(
            "19-start-lang",
            "Start mit langen Wörtern, vollem Akku und vielen Aufnahmen",
            Screen::Start,
            {
                let mut long = d;
                long.header.battery_percent = Some(100);
                long.header.wifi = false;
                long.header.pending = 120;
                long.header.stand = Some(Time::new(23, 59));
                long.today = Some(Date::new(2026, 9, 30));
                long.next = Some(NextItem {
                    kind: NextKind::Task,
                    date: Some(Date::new(2026, 10, 1)),
                    time: Some(Time::new(23, 45)),
                    text: "Haftpflichtversicherungsunterlagen für Frau Größenwahn-Schönfeld \
                           kopieren und zurückschicken",
                });
                long.briefing = "Rindfleischetikettierungsüberwachungsaufgabe prüfen, \
                                 Übergabeprotokoll für Müßiggang GmbH, danach Äpfel, Öl und \
                                 Überraschungseier für die Geburtstagsfeier einkaufen.";
                long
            },
        ),
        scene(
            "20-aufnahme-lang",
            "Aufnahme mit langem Plugin-Namen",
            Screen::Recording {
                plugin: 4,
                started: Time::new(23, 59),
                paused: false,
                markers: 12,
            },
            d,
        ),
    ]
}

/// Rendert eine Szene in einen Puffer.
#[must_use]
pub fn render(scene: &Scene) -> Framebuffer {
    let mut fb = Framebuffer::new(scene.rotate_180);
    match render_screen(scene.screen, &scene.data, &mut fb) {
        Ok(()) => fb,
        Err(never) => match never {},
    }
}

/// Puffer als PBM (P4). Das Format speichert wie der Puffer 1 Bit je Pixel,
/// 1 = schwarz, Zeilen auf ganze Bytes aufgefüllt.
#[must_use]
pub fn to_pbm(fb: &Framebuffer) -> Vec<u8> {
    let mut out = format!("P4\n{WIDTH} {HEIGHT}\n").into_bytes();
    out.extend_from_slice(fb.as_bytes());
    out
}

/// Schreibt den Puffer als Graustufen-PNG, vergrößert um `scale`.
///
/// # Errors
///
/// Datei- oder Kodierfehler.
pub fn write_png(fb: &Framebuffer, path: &Path, scale: u32) -> io::Result<()> {
    let (w, h) = (WIDTH * scale, HEIGHT * scale);
    let mut pixels = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let black = fb.is_black(x / scale, y / scale);
            pixels.push(if black { 0u8 } else { 255u8 });
        }
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    writer.write_image_data(&pixels).map_err(io::Error::other)?;
    writer.finish().map_err(io::Error::other)
}
