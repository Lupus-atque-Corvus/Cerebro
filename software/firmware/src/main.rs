//! Firmware für Cerebro, Stand Meilenstein F1 (Spezifikation 10):
//! Power-Hold auf GPIO17, Log über USB-Serial-JTAG, Pegel von BOOT, HOCH,
//! RUNTER, REC und PWR sowie die Akkuspannung im Log; Tasten und Konsole
//! gehen über die Gestenerkennung in die Oberfläche (`cerebro-core`).

mod anzeige;
mod audio;
mod aufnahme;
mod board;
mod bus;
mod daten;
mod daten_logik;
mod display_messung;
mod einrichtung;
mod energie;
mod epd_hw;
mod ident;
mod ki;
mod ki_antwort;
mod konsole;
mod netz;
mod plugins;
mod rueckmeldung;
mod sd;
mod uhr;
mod web;
mod wiederherstellung;
mod zusatzplatine;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cerebro_core::battery::{BatteryAlarm, BatteryGuard, battery_mv, battery_percent, mean_mv};
use cerebro_core::dock::WakePulseFilter;
use cerebro_core::feedback::Cue;
use cerebro_core::levels::{Level, LevelWatch};
use cerebro_core::power::PowerWatch;
use cerebro_core::ui::data::{Controller, PowerSwitch};
use cerebro_core::ui::data::{SetupAccess, WebAccess};
use cerebro_core::ui::gestures::{KeyEvent, Recognizer, logical_buttons, parse_console};
use cerebro_core::ui::input::Gesture;
use cerebro_core::ui::state::{Action, ErrorKind, Event, MessageKind, Screen, Ui};
use esp_idf_svc::hal::adc::attenuation::DB_12;
use esp_idf_svc::hal::adc::oneshot::config::{AdcChannelConfig, Calibration};
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::gpio::{Input, Pin, PinDriver, Pull};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use esp_idf_svc::sys;
use log::{info, warn};

/// Abtastintervall der Tasten in ms.
const POLL_MS: u32 = 10;

/// Abstand, in dem der Statuspuffer erneut abgegeben wird (Planer prüft das tägliche Auffrischen).
const STATUS_INTERVAL: Duration = Duration::from_secs(60);

/// Der Akkuwert in der Kopfzeile ändert sich erst ab dieser Differenz (in %),
/// damit Messrauschen keine Refreshs auslöst.
const BATTERY_HYSTERESIS: u8 = 10;

/// Abstand zwischen zwei Akkumessungen im Log.
const BATTERY_INTERVAL: Duration = Duration::from_secs(10);

/// Verzögerung des Startberichts in ms, siehe `run`.
const STARTUP_REPORT_DELAY_MS: u32 = 3000;

/// Anzahl ADC-Messungen je Akkuwert.
const BATTERY_SAMPLES: usize = 16;

/// Kennung für gültige Daten in `RUN_RECORD`.
const RUN_RECORD_MAGIC: u32 = 0xCE7E_B70F;

/// Steckbrief des laufenden Starts im RTC-Speicher.
///
/// `.rtc_noinit` wird beim Start weder geladen noch genullt. Der Inhalt
/// übersteht deshalb Resets ohne Stromunterbrechung, auch den Reset über
/// USB, den das Öffnen des COM-Ports oder espflash auslöst. Nach so einem
/// Reset zeigt das Log, wie lange der vorige Lauf schon lief und womit er
/// begann. So lässt sich ein Start im Akkubetrieb nachweisen, obwohl beim
/// Anstecken von USB nichts mitgeschrieben wurde. Nach dem Flashen meldet
/// das Log den Lauf der vorher installierten Firmware.
#[repr(C)]
#[derive(Clone, Copy)]
struct RunRecord {
    magic: u32,
    reset_reason: sys::esp_reset_reason_t,
    uptime_s: u32,
    /// `!uptime_s`, zusätzliche Prüfung gegen Zufallsinhalt nach dem Einschalten.
    uptime_check: u32,
}

#[unsafe(link_section = ".rtc_noinit")]
static mut RUN_RECORD: RunRecord = RunRecord {
    magic: 0,
    reset_reason: 0,
    uptime_s: 0,
    uptime_check: 0,
};

fn main() {
    // Zuerst Power-Hold und LED aus, noch vor Logger und Treibern.
    secure_outputs();

    sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    // Steckbrief des vorigen Laufs lesen. Überschrieben wird er erst, wenn er
    // im Log steht, damit ein schneller zweiter Reset den Nachweis nicht löscht.
    let previous = read_run_record();
    // SAFETY: Liest nur den gespeicherten Reset-Grund.
    let reset_reason = unsafe { sys::esp_reset_reason() };

    if let Err(err) = run(previous, reset_reason) {
        // Power-Hold bleibt gesetzt, das Board bleibt an und das Log lesbar.
        log::error!("F0 abgebrochen: {err}");
        // Lang genug zum Lesen, dann aus: Ohne Hauptschleife wirkt der Einschalter nicht, und
        // der Akku liefe leer.
        esp_idf_svc::hal::delay::FreeRtos::delay_ms(600_000);
        energie::power_off("Start gescheitert", PowerSwitch::Slider);
    }
}

/// Bringt die kritischen Pins vor allem anderen in einen sicheren Zustand.
///
/// - GPIO17 (Power-Hold) HIGH, sonst schaltet das Board im Akkubetrieb ab.
/// - GPIO44 (Status-LED, aktiv LOW) HIGH, also aus. Der interne Pull-up, den der
///   Pad nach dem Reset hat, bleibt an.
/// - GPIO43 (VBUS-Erkennung) Eingang ohne Pull-up: nach dem Reset treibt ihn UART0
///   als TXD gegen den Spannungsteiler der Zusatzplatine.
///
/// Je Pin erst den Pegel setzen, dann die Richtung, dann einen eventuellen
/// Hold lösen: so entsteht kein kurzer Puls auf den falschen Pegel (ESP-IDF-Doku
/// zu `gpio_hold_dis`). Rohaufrufe, weil die HAL-Treiber erst nach
/// `link_patches` und `Peripherals::take` bereitstehen.
fn secure_outputs() {
    for (gpio, pull) in [
        (board::POWER_HOLD, sys::gpio_pull_mode_t_GPIO_FLOATING),
        (board::STATUS_LED, sys::gpio_pull_mode_t_GPIO_PULLUP_ONLY),
    ] {
        // SAFETY: Reine Registerzugriffe auf feste Pins, die zu diesem
        // Zeitpunkt noch kein Treiber besitzt.
        unsafe {
            sys::gpio_set_level(gpio, 1);
            sys::gpio_set_direction(gpio, sys::gpio_mode_t_GPIO_MODE_OUTPUT);
            sys::gpio_set_level(gpio, 1);
            sys::gpio_set_pull_mode(gpio, pull);
            sys::gpio_hold_dis(gpio);
        }
    }
    // SAFETY: Wie oben. Den Hold setzte frühere Firmware (GPIO43 war die LED).
    unsafe {
        sys::gpio_set_direction(board::VBUS, sys::gpio_mode_t_GPIO_MODE_INPUT);
        sys::gpio_set_pull_mode(board::VBUS, sys::gpio_pull_mode_t_GPIO_FLOATING);
        sys::gpio_hold_dis(board::VBUS);
    }
}

/// Ob ausdrücklich das alte Farbpanel (SSD2681) gewählt ist: `controller` = 0.
/// Ohne Eintrag gilt das neue Panel (SSD1680).
fn old_panel_selected(
    settings: &EspNvs<esp_idf_svc::nvs::NvsDefault>,
) -> Result<bool, sys::EspError> {
    Ok(settings.get_u8("controller")? == Some(0))
}

fn run(
    previous: Option<RunRecord>,
    reset_reason: sys::esp_reset_reason_t,
) -> Result<(), sys::EspError> {
    // Die USB-Serial-JTAG-Konsole verwirft Ausgaben, bis der Host nach dem
    // Reset wieder verbunden ist; der Startbericht kommt deshalb verzögert.
    // Power-Hold und LED sind zu diesem Zeitpunkt längst gesetzt.
    esp_idf_svc::hal::delay::FreeRtos::delay_ms(STARTUP_REPORT_DELAY_MS);
    log_startup(reset_reason);
    match previous {
        Some(record) => info!(
            "Vorheriger Lauf: begann mit Reset {}, lief mindestens {} s",
            reset_reason_name(record.reset_reason),
            record.uptime_s
        ),
        None => info!("Vorheriger Lauf: keine gültigen Daten (Einschalten)"),
    }
    write_run_record(reset_reason);
    let reset_reason_text = reset_reason_name(reset_reason);

    let p = Peripherals::take()?;

    // Messreihe statt F0-Protokoll: Die Pins gehören dann dem Display-Treiber. Beide
    // Werkzeuge sprechen nur den Befehlssatz des alten Farbpanels (SSD2681).
    if cfg!(any(feature = "display-ident", feature = "display-messung")) {
        let settings = EspNvs::new(EspDefaultNvsPartition::take()?, "cerebro", true)?;
        if !old_panel_selected(&settings)? {
            log::error!(
                "Messbefehl abgelehnt: In den Einstellungen ist nicht das alte Panel (SSD2681) gewählt"
            );
            return Err(sys::EspError::from_infallible::<
                { sys::ESP_ERR_INVALID_STATE },
            >());
        }
        // Die Werkzeuge öffnen die NVS-Partition selbst.
        drop(settings);
        if cfg!(feature = "display-ident") {
            return ident::run(p);
        }
        return display_messung::run(p);
    }

    // Vor der Karte: Schaltet der Bus den Audioteil danach ein, antwortet die Karte nicht mehr
    // (0x107 bei jedem Zugriff, gemessen 23.12.2026 mit 3,6 V am Akku).
    let bus = bus::open(p.i2c0, p.pins.gpio47, p.pins.gpio48, p.pins.gpio42)?;
    // Karte und NVS vor dem Anzeige-Task: Der Task liest das Bild von der Karte.
    let _sd = sd::mount(p.sdmmc0, p.pins.gpio39, p.pins.gpio40, p.pins.gpio41)
        .inspect_err(|err| warn!("Keine microSD eingehängt: {err}"))
        .ok();
    if _sd.is_some() {
        // Der erste Aufruf zählt den freien Platz unter Umständen über die ganze Karte aus;
        // hier stört das nicht, beim Druck auf REC schon.
        let t = Instant::now();
        let free = sd::space().map(|(_, free)| free / 1_048_576);
        info!(
            "Karte: {free:?} MB frei, ermittelt in {} ms",
            t.elapsed().as_millis()
        );
        // Vor allem anderen, was die Aufnahmen liest.
        let root = format!("{}{}", sd::MOUNT_POINT, aufnahme::ROOT);
        let (repaired, errors) = wiederherstellung::run(std::path::Path::new(&root));
        info!("Wiederherstellung: {repaired} abgebrochene Aufnahmen fertiggestellt");
        for err in errors {
            warn!("Wiederherstellung gescheitert: {err}");
        }
        daten::refresh();
    }
    let nvs_partition = EspDefaultNvsPartition::take()?;
    let settings = EspNvs::new(nvs_partition.clone(), "cerebro", true)?;
    let rotate_180 = settings.get_u8("rotate_180")?.unwrap_or(0) != 0;
    let board_present = zusatzplatine::detect(&bus);
    // Ohne gespeicherte Wahl gilt mit Zusatzplatine der Schieber (Spezifikation 4).
    let power_switch = match settings.get_u8("einschalter")? {
        Some(1) => PowerSwitch::Slider,
        None if board_present => PowerSwitch::Slider,
        _ => PowerSwitch::Button,
    };
    let announcements = settings.get_u8("ansagen")?.unwrap_or(0) != 0;
    let controller = if old_panel_selected(&settings)? {
        Controller::Ssd2681
    } else {
        Controller::Ssd1680
    };
    info!(
        "Einstellungen: Drehung {}, Einschalter {power_switch:?}, Ansagen {}, Display {controller:?}",
        if rotate_180 { "180°" } else { "aus" },
        if announcements { "an" } else { "aus" }
    );

    // Anzeige-Task: Statusseite beim Start, danach alle 60 s derselbe Auftrag, damit
    // der Planer das tägliche Auffrischen auslösen kann (Spezifikation 2.3).
    let anzeige = anzeige::Anzeige::spawn(
        p.spi2,
        bus.clone(),
        (
            p.pins.gpio6,
            p.pins.gpio8,
            p.pins.gpio9,
            p.pins.gpio10,
            p.pins.gpio11,
            p.pins.gpio12,
            p.pins.gpio13,
        ),
        nvs_partition.clone(),
        controller,
    )
    .map_err(|err| {
        log::error!("Anzeige-Task startet nicht: {err}");
        sys::EspError::from_infallible::<{ sys::ESP_FAIL }>()
    })?;
    // SAFETY: Liest nur die Heap-Größe.
    let free_heap_kb = unsafe { sys::esp_get_free_heap_size() } / 1024;
    let mut request = anzeige::Request {
        content: anzeige::Content::Screen,
        screen: Screen::Start,
        free_heap_kb,
        battery_percent: None,
        rotate_180,
        power_switch,
        announcements,
        controller,
        pending: 0,
        plugins: &[],
        default_plugin: 0,
        active: false,
        setup: None,
        web: None,
    };
    anzeige.submit(request);
    let mut next_status = Instant::now() + STATUS_INTERVAL;

    // Auf dem unmodifizierten Board hängt an der LED nichts; konfiguriert wird sie trotzdem.
    // Der Pegel steht seit secure_outputs() im Ausgangsregister.
    let led = PinDriver::output(p.pins.gpio44)?;
    expect_pin("Status-LED", led.pin(), board::STATUS_LED)?;
    let vibration = board_present
        .then(|| zusatzplatine::Vibration::open(&bus, &settings))
        .and_then(|opened| {
            opened
                .inspect_err(|err| warn!("Haptik nicht verfügbar: {err}"))
                .ok()
        });
    let audio = audio::Audio::open(
        p.i2s0,
        (
            p.pins.gpio14,
            p.pins.gpio15,
            p.pins.gpio38,
            p.pins.gpio16,
            p.pins.gpio45,
            p.pins.gpio46,
        ),
        &bus,
    )
    .inspect_err(|err| warn!("Audio nicht verfügbar, keine Aufnahme möglich: {err}"))
    .ok();
    let mut feedback = rueckmeldung::Rueckmeldung::new(led, vibration, audio.clone())?;
    let mut recording = aufnahme::Aufnahme::new(_sd.is_some(), bus.clone(), audio.clone());
    if let Some(loaded) = plugins::load() {
        apply_plugins(loaded, &mut request, &mut recording);
        anzeige.submit(request);
    }
    let recording_flag = Arc::new(AtomicBool::new(false));
    let netz = netz::Netz::spawn(
        p.modem,
        nvs_partition,
        Arc::clone(&recording_flag),
        bus.clone(),
    )
    .inspect_err(|err| warn!("WLAN nicht verfügbar: {err}"))
    .ok();

    // Eingänge mit internem Pull-up, aktiv LOW (Pinbelegung CLAUDE.md).
    let mut inputs: [(&str, PinDriver<'_, Input>); 5] = [
        ("BOOT", PinDriver::input(p.pins.gpio0, Pull::Up)?),
        ("HOCH", PinDriver::input(p.pins.gpio1, Pull::Up)?),
        ("RUNTER", PinDriver::input(p.pins.gpio2, Pull::Up)?),
        ("REC", PinDriver::input(p.pins.gpio3, Pull::Up)?),
        ("PWR", PinDriver::input(p.pins.gpio18, Pull::Up)?),
    ];
    let expected = [board::BOOT, board::UP, board::DOWN, board::REC, board::PWR];
    for ((name, pin), gpio) in inputs.iter().zip(expected) {
        expect_pin(name, pin.pin(), gpio)?;
    }
    let vbus_pin = PinDriver::input(p.pins.gpio43, Pull::Floating)?;
    expect_pin("VBUS", vbus_pin.pin(), board::VBUS)?;
    // Ohne Zusatzplatine hängt der Pin in der Luft, sein Pegel sagt dann nichts.
    let vbus_present = || board_present && vbus_pin.is_high();

    // Akku: ADC1 Kanal 3, 12 dB, Curve-Fitting wie im Waveshare-Beispiel 01_ADC_Test.
    let battery_pin = p.pins.gpio4;
    expect_pin("Akku", battery_pin.pin(), board::BATTERY)?;
    // Scheitert die Einrichtung, laufen die Tasten trotzdem weiter.
    let adc = AdcDriver::new(p.adc1)
        .inspect_err(|err| warn!("ADC1 nicht verfügbar, keine Akkumessung: {err}"))
        .ok();
    let adc_config = AdcChannelConfig {
        attenuation: DB_12,
        calibration: Calibration::Curve,
        ..Default::default()
    };
    let mut battery = adc.as_ref().and_then(|adc| {
        AdcChannelDriver::new(adc, battery_pin, &adc_config)
            .inspect_err(|err| warn!("Akkukanal GPIO4 nicht verfügbar: {err}"))
            .ok()
    });

    let start = Instant::now();
    let now_ms = || u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);

    let mut watches = inputs.each_mut().map(|(name, pin)| {
        let level = Level::from_is_high(pin.is_high());
        info!("Pegel {name} GPIO{}: {level} (Start)", pin.pin());
        LevelWatch::new(level, now_ms())
    });

    let mut vbus = LevelWatch::new(Level::from_is_high(vbus_present()), now_ms());
    let mut wake_pulse = WakePulseFilter::new(vbus_present());

    let mut ui = Ui::new();
    let mut shown_snap = daten::snapshot();
    let mut completing: Option<std::thread::JoinHandle<std::io::Result<()>>> = None;
    let mut console_setup = false;
    let mut console_web = false;
    let mut setup_active_before = false;
    let mut web_active_before = false;
    let mut recognizer = Recognizer::new();
    // Mit Zusatzplatine von Anfang an scharf: Startet das Dock ein ausgeschaltetes Gerät (Schieber
    // auf AUS), geht es gleich wieder aus, statt nach dem Abnehmen den Akku zu leeren.
    let mut power = PowerWatch::new(board_present || inputs[4].1.is_low(), now_ms());
    let mut pwr_armed = false;
    let console = konsole::start()
        .inspect_err(|err| warn!("Konsole nicht verfügbar, keine virtuellen Tasten: {err}"))
        .ok();
    info!(
        "Bedienung: HOCH, RUNTER, REC (BOOT gilt als REC, PWR im Modus taster als RUNTER); Konsole: hoch, runter, rec, mit kurz, lang oder doppelt, dazu bild und muster start|marker|gespeichert|frage|fehler|akku|klick, pruefe, wlan <1-5> <ssid>|<passwort>, host <url> <token>, manifest <json>, haptik kalibrieren"
    );
    let mut next_battery = Instant::now();
    let mut battery_guard = BatteryGuard::new();
    loop {
        write_run_record(reset_reason);
        for ((name, pin), watch) in inputs.iter().zip(watches.iter_mut()) {
            let level = Level::from_is_high(pin.is_high());
            if let Some(change) = watch.update(level, now_ms()) {
                info!(
                    "Pegel {name} GPIO{}: {} -> {} bei {} ms, vorher {} ms gehalten, Wechsel {}",
                    pin.pin(),
                    change.from,
                    change.to,
                    change.at_ms,
                    change.held_ms,
                    watch.changes()
                );
            }
        }

        // Gesten aus den Tasten (BOOT zählt als REC) und aus der Konsole.
        let now = now_ms();
        let mut gestures: Vec<Gesture> = Vec::new();
        // In jedem Durchlauf und RUNTER vor VBUS lesen: Fällt die Flanke dazwischen, ist VBUS
        // schon da, wenn der Weckimpuls auf RUNTER erscheint.
        let down_low = inputs[2].1.is_low();
        let has_vbus = vbus_present();
        if vbus.update(Level::from_is_high(has_vbus), now).is_some() {
            info!(
                "VBUS: {} bei {now} ms",
                if has_vbus {
                    "da (Dock oder USB)"
                } else {
                    "weg"
                }
            );
        }
        let down = wake_pulse.update(has_vbus, down_low, now);
        // Wer PWR zum Einschalten hält, löst damit keine Taste aus: PWR zählt erst nach dem ersten Loslassen.
        let pwr_low = inputs[4].1.is_low();
        pwr_armed |= !pwr_low;
        let raw = logical_buttons(
            inputs[1].1.is_low(),
            down,
            inputs[3].1.is_low(),
            inputs[0].1.is_low(),
            pwr_low && pwr_armed,
            request.power_switch == PowerSwitch::Button,
        );
        recognizer.update(raw, now, &mut |event| match event {
            KeyEvent::Gesture(gesture) => gestures.push(gesture),
            KeyEvent::LongReleased(button) => info!("Taste {button:?}: lang gehalten, losgelassen"),
        });
        let mut toggle_image = false;
        let mut changed = false;
        while let Some(line) = console.as_ref().and_then(|rx| rx.try_recv().ok()) {
            match parse_console(&line) {
                Some(gesture) => gestures.push(gesture),
                None if line.trim().eq_ignore_ascii_case("bild") => toggle_image = true,
                // Prüfhilfe für F2: Aufnahme und Warten auf Antwort ohne echte Aufnahme nachstellen.
                None if line.trim().starts_with("test ") => {
                    match line.trim()["test ".len()..].trim() {
                        "aufnahme an" => feedback.set_recording(true),
                        // Die LED zeigt jede echte Aufnahme an und hält den Motor aus (CLAUDE.md).
                        "aufnahme aus" if recording.is_busy() => {
                            warn!("Konsole: Aufnahme läuft, die LED bleibt an")
                        }
                        "aufnahme aus" => feedback.set_recording(false),
                        "warten an" => feedback.set_waiting_for_answer(true),
                        "warten aus" => feedback.set_waiting_for_answer(false),
                        "quelle zaehler" => recording.use_ramp = true,
                        "quelle mikro" => recording.use_ramp = false,
                        "ton start" | "ton fehler" => {
                            if let Some(a) = &audio {
                                a.tone(if line.ends_with("start") {
                                    cerebro_core::feedback::Tone::Start
                                } else {
                                    cerebro_core::feedback::Tone::Error
                                });
                            }
                        }
                        // Prüfung F8: Herunterfahren wie mit PWR, Wecken nach 15 s.
                        "aus" => {
                            feedback.stop_motor();
                            recording.action(Action::StopRecording, now, &mut feedback);
                            anzeige.stop(Duration::from_secs(30));
                            energie::power_off_with(
                                "Konsole (Prüfung)",
                                request.power_switch,
                                Some(15),
                            );
                        }
                        _ => warn!("Konsole: unbekannter Test {line:?}"),
                    }
                }
                None if netz::console(&line, &settings) => {}
                None if ki::console(&line, &settings, &|| {
                    if let Some(n) = &netz {
                        n.sync();
                    }
                }) => {}
                // Prüfung Einrichtungsseite ohne Menü; Zugang erscheint im Log.
                None if line.trim() == "einrichtung" => match &netz {
                    Some(n) => {
                        console_setup = true;
                        n.setup();
                    }
                    None => warn!("Konsole: kein WLAN-Treiber"),
                },
                // Prüfung Web-Ansicht ohne Menü; die PIN erscheint im Log.
                None if line.trim() == "web" => match &netz {
                    Some(n) => {
                        console_web = true;
                        n.web();
                    }
                    None => warn!("Konsole: kein WLAN-Treiber"),
                },
                // Manifest ohne WLAN von Hand setzen (Einrichtung, Prüfung F7).
                None if line.trim().starts_with("manifest ") => {
                    match plugins::store(line.trim()["manifest ".len()..].trim()) {
                        Some(loaded) => {
                            apply_plugins(loaded, &mut request, &mut recording);
                            changed = true;
                        }
                        None => warn!("Konsole: Manifest ungültig oder nicht gespeichert"),
                    }
                }
                // Prüfung Wiedergabe: WAV von der Karte über den Lautsprecher.
                None if line.trim().starts_with("spiele ") => match &audio {
                    Some(a) => a.play_wav(line.trim()["spiele ".len()..].trim()),
                    None => warn!("Konsole: kein Codec"),
                },
                None if line.trim() == "karte" => match sd::space() {
                    Some((total, free)) => info!(
                        "Karte: Volume {} MB, frei {} MB",
                        total / 1_048_576,
                        free / 1_048_576
                    ),
                    None => warn!("Karte: Größe nicht lesbar (nicht eingehängt?)"),
                },
                // Einmal nach dem Einbau des Motors (Zusatzplatine).
                None if line.trim() == "haptik kalibrieren" => match &mut feedback.vibration {
                    // Auch der bevorstehende Start zählt: Die Kalibrierung hielte ihn auf.
                    Some(_) if recording.is_busy() => warn!("Konsole: Aufnahme läuft"),
                    Some(v) => v.calibrate(&settings),
                    None => warn!("Konsole: keine Zusatzplatine"),
                },
                None if line.trim() == "pruefe" => {
                    info!("Aufnahme prüfen: {}", aufnahme::verify_last())
                }
                None if line.trim().starts_with("muster ") => {
                    match Cue::parse(&line.trim()["muster ".len()..]) {
                        Some(cue) => feedback.cue(cue, now),
                        None => warn!("Konsole: unbekanntes Muster {line:?}"),
                    }
                }
                None => warn!("Konsole: unbekannter Befehl {line:?}"),
            }
        }
        let mut ui_events: Vec<Event> = Vec::new();
        // Solange das Bild von der Karte steht, verlässt jede Taste nur das Bild; die Geste
        // selbst verfällt, damit nichts unsichtbar umgestellt wird.
        if request.content == anzeige::Content::Image && !gestures.is_empty() {
            request.content = anzeige::Content::Screen;
            gestures.clear();
            changed = true;
        }
        let snap = daten::snapshot();
        // Neuer Stand (abgehakt, eingeordnet): gleich zeichnen, damit die Auswahl zur Anzeige passt.
        if !Arc::ptr_eq(&snap, &shown_snap) {
            shown_snap = Arc::clone(&snap);
            changed = true;
        }
        let view = daten::view(&snap, None, None);
        for gesture in gestures {
            let data = anzeige::ui_data(&request, &view, anzeige::blank_header(), None);
            let output = ui.handle(Event::Gesture(gesture), now, &data);
            info!(
                "Geste {:?} {:?}: Bildschirm {:?}, Rückmeldung {:?}, Aktion {:?}",
                gesture.button,
                gesture.press,
                ui.screen(),
                output.feedback,
                output.action
            );
            if output.feedback.is_some() {
                feedback.cue(Cue::KeyClick, now);
            }
            if let Some(action) = output.action {
                if action == Action::StartWifiSetup
                    && let Some(n) = &netz
                {
                    n.setup();
                }
                if action == Action::StartWebView
                    && let Some(n) = &netz
                {
                    n.web();
                }
                if action == Action::Sync
                    && let Some(n) = &netz
                {
                    n.sync();
                }
                if let Action::CompleteTask(index) = action {
                    // Nur, wenn das Display diesen Stand schon zeigt: Hat sich die Liste gerade
                    // geändert, hakte der Index sonst eine andere Aufgabe ab, ohne Rückweg.
                    if completing.is_none()
                        && anzeige.shows(&snap)
                        && let Some(task) = snap.tasks().get(index)
                    {
                        let id = task.id.clone();
                        // Eigener Thread: Die Karte stockt bis 3,6 s, und der Stapel hier ist knapp.
                        completing = std::thread::Builder::new()
                            .stack_size(8192)
                            .spawn(move || daten::mark_done(&id))
                            .map_err(|err| warn!("Abhaken nicht gestartet: {err}"))
                            .ok();
                    } else {
                        info!("Abhaken verworfen: Die Liste ist noch nicht gezeichnet");
                        feedback.cue(Cue::Error, now);
                    }
                }
                ui_events.extend(recording.action(action, now, &mut feedback));
                apply_action(action, &mut request, &settings);
            }
            changed = true;
        }
        if let Some(handle) = completing.take_if(|h| h.is_finished())
            && !matches!(handle.join(), Ok(Ok(())))
        {
            warn!("Aufgabe nicht abgehakt");
            // Eine laufende Aufnahme behält ihren Bildschirm, und der Motor bleibt aus.
            if !recording.is_busy() {
                feedback.cue(Cue::Error, now);
                ui_events.push(Event::Failed(ErrorKind::Other));
            }
        }
        ui_events.extend(recording.poll(now, &mut feedback));
        // Beginnt eine Aufnahme, geht der Funk sofort aus (CLAUDE.md: kein Funk beim Aufnehmen).
        let busy = recording.is_busy();
        if recording_flag.swap(busy, Ordering::SeqCst) != busy
            && busy
            && let Some(n) = &netz
        {
            n.radio_off();
        }
        for event in ui_events {
            if event == Event::RecordingSaved
                && let Some(n) = &netz
            {
                n.wake();
            }
            let data = anzeige::ui_data(&request, &view, anzeige::blank_header(), None);
            ui.handle(event, now, &data);
            changed = true;
        }
        // Zugangsdaten sofort zeigen, auch wenn der Dienst erst lange nach dem Tastendruck steht.
        let mut access_shown = false;
        let data = anzeige::ui_data(&request, &view, anzeige::blank_header(), None);
        ui.handle(Event::Tick, now, &data);
        if toggle_image {
            request.content = if request.content == anzeige::Content::Screen
                && std::path::Path::new(sd::IMAGE_PATH).exists()
            {
                anzeige::Content::Image
            } else {
                anzeige::Content::Screen
            };
            changed = true;
        }
        if let Some(n) = &netz {
            if n.status.manifest_loaded.swap(false, Ordering::SeqCst)
                && let Some(loaded) = plugins::load()
            {
                apply_plugins(loaded, &mut request, &mut recording);
                changed = true;
            }
            let pending = n.status.pending.load(Ordering::Relaxed);
            if pending != request.pending {
                request.pending = pending;
                changed = true;
            }
            // Einrichtungs-WLAN: Zugang aufs Display, Ende, wenn der Bildschirm verlassen wird.
            let access = n
                .status
                .setup_ready
                .load(Ordering::SeqCst)
                .then(einrichtung::access)
                .flatten()
                .map(|a| SetupAccess {
                    ssid: a.ssid.as_str(),
                    password: a.password.as_str(),
                });
            if access != request.setup {
                request.setup = access;
                changed = true;
                access_shown |= access.is_some();
                if let (Some(a), true) = (access, console_setup) {
                    // Nur für die Prüfung über die Konsole; auf dem Display steht es ohnehin.
                    info!(
                        "Einrichtung (Konsole): WLAN {} Passwort {}",
                        a.ssid, a.password
                    );
                }
            }
            let setup_active = n.status.setup_active.load(Ordering::SeqCst);
            let on_setup_screen = ui.screen() == Screen::Message(MessageKind::WifiSetup);
            // Pegel statt Flanke: Auch ein verspätet beginnender Lauf endet, wenn niemand mehr
            // hinsieht. Von der Konsole gestartet gibt es keinen Bildschirm.
            if setup_active && !on_setup_screen && !console_setup {
                n.cancel_setup();
            }
            // Web-Ansicht: Zugang aufs Display, Ende, wenn der Bildschirm verlassen wird.
            let web_info = n
                .status
                .web_ready
                .load(Ordering::SeqCst)
                .then(web::info)
                .flatten()
                .map(|i| WebAccess {
                    host: i.host.as_str(),
                    ip: i.ip.as_str(),
                    pin: i.pin.as_str(),
                });
            if web_info != request.web {
                request.web = web_info;
                changed = true;
                access_shown |= web_info.is_some();
                if let (Some(w), true) = (web_info, console_web) {
                    // Nur für die Prüfung über die Konsole; auf dem Display steht sie ohnehin.
                    info!("Web-Ansicht (Konsole): {} PIN {}", w.host, w.pin);
                }
            }
            let on_web_screen = ui.screen() == Screen::Message(MessageKind::WebView);
            let web_active = n.status.web_active.load(Ordering::SeqCst);
            if web_active && !on_web_screen && !console_web {
                n.cancel_web();
            }
            // Ein Dienst, der von selbst endet (Zeit, gespeichert, Aufnahme), schließt seinen Bildschirm;
            // gelang die Verbindung nicht, kommt stattdessen die Fehlermeldung.
            let event = if web_active_before && !web_active {
                Some(
                    if n.status.web_failed.load(Ordering::SeqCst) && on_web_screen {
                        Event::Failed(ErrorKind::NoWifi)
                    } else {
                        Event::ServiceEnded
                    },
                )
            } else if setup_active_before && !setup_active {
                Some(Event::ServiceEnded)
            } else {
                None
            };
            if let Some(event) = event {
                let data = anzeige::ui_data(&request, &view, anzeige::blank_header(), None);
                ui.handle(event, now, &data);
                changed = true;
            }
            console_web &= web_active || !web_active_before;
            console_setup &= setup_active || !setup_active_before;
            web_active_before = web_active;
            setup_active_before = setup_active;
        }
        if changed || ui.screen() != request.screen {
            request.screen = ui.screen();
            // SAFETY: Liest nur die Heap-Größe.
            request.free_heap_kb = unsafe { sys::esp_get_free_heap_size() } / 1024;
            request.active = ui.is_active(now) || toggle_image || access_shown;
            anzeige.submit(request);
            request.active = false;
        }
        if power.update(request.power_switch, inputs[4].1.is_low(), now) {
            shutdown(
                "Einschalter",
                request.power_switch,
                &mut recording,
                &mut feedback,
                &anzeige,
                now,
            );
        }

        if Instant::now() >= next_status {
            next_status += STATUS_INTERVAL;
            anzeige.submit(request);
        }

        if Instant::now() >= next_battery {
            // Nicht aufholen: Drei Messungen in einer Lastspitze schalteten sonst ab.
            next_battery = Instant::now() + BATTERY_INTERVAL;
            let battery_text = match (adc.as_ref(), battery.as_mut()) {
                (Some(adc), Some(channel)) => match measure_battery_mv(adc, channel) {
                    Ok(adc_mv) => {
                        let mv = battery_mv(u32::from(adc_mv));
                        let percent = battery_percent(mv);
                        match battery_guard.update(mv) {
                            Some(BatteryAlarm::Low) => {
                                warn!("Akku unter 15 % ({mv} mV)");
                                feedback.cue(Cue::BatteryLow, now_ms());
                            }
                            // Im Dock lädt der Akku gerade.
                            Some(BatteryAlarm::Shutdown) if has_vbus => {}
                            Some(BatteryAlarm::Shutdown) => shutdown(
                                "Akku leer",
                                request.power_switch,
                                &mut recording,
                                &mut feedback,
                                &anzeige,
                                now_ms(),
                            ),
                            None => {}
                        }
                        let changed = match (request.battery_percent, percent) {
                            (None, None) => false,
                            (Some(shown), Some(now)) => shown.abs_diff(now) >= BATTERY_HYSTERESIS,
                            _ => true,
                        };
                        if changed {
                            request.battery_percent = percent;
                        }
                        format!(
                            "Akku {mv} mV (ADC {adc_mv} mV), Anzeige {:?} %",
                            request.battery_percent
                        )
                    }
                    Err(err) => format!("Akku: Messung fehlgeschlagen ({err})"),
                },
                _ => "Akku: keine Messung".to_owned(),
            };
            let pins: Vec<String> = inputs
                .iter()
                .zip(watches.iter())
                .map(|((name, _), w)| format!("{name}={}", w.level()))
                .collect();
            // Laufzeit seit dem Reset und Reset-Grund in jeder Zeile: Wer USB
            // erst später ansteckt, sieht so, wie lange der Lauf schon dauert.
            info!(
                "Laufzeit {} s, Reset {reset_reason_text} | {battery_text} | {} VBUS={} | Stapelreserve Haupttask {} B, Heap intern frei {} KB, kleinster {} KB",
                uptime_s(),
                pins.join(" "),
                if board_present {
                    vbus.level().as_str()
                } else {
                    "-"
                },
                stack_reserve(),
                // SAFETY: Lesen nur Zähler des Heaps.
                unsafe { sys::heap_caps_get_free_size(sys::MALLOC_CAP_INTERNAL) } / 1024,
                unsafe { sys::heap_caps_get_minimum_free_size(sys::MALLOC_CAP_INTERNAL) } / 1024
            );
        }

        feedback.poll(now_ms());
        esp_idf_svc::hal::delay::FreeRtos::delay_ms(POLL_MS);
    }
}

/// Übernimmt die Plugins aus dem Manifest in Oberfläche und Aufnahme.
fn apply_plugins(
    loaded: plugins::Loaded,
    request: &mut anzeige::Request,
    recording: &mut aufnahme::Aufnahme,
) {
    request.plugins = loaded.menu;
    request.default_plugin = loaded.default;
    recording.set_plugins(loaded.plugins);
}

/// Beendet eine laufende Aufnahme (gespeichert), wartet einen laufenden Refresh ab
/// und fährt herunter.
fn shutdown(
    reason: &str,
    mode: PowerSwitch,
    recording: &mut aufnahme::Aufnahme,
    feedback: &mut rueckmeldung::Rueckmeldung,
    anzeige: &anzeige::Anzeige,
    now: u64,
) -> ! {
    feedback.stop_motor();
    recording.action(Action::StopRecording, now, feedback);
    anzeige.stop(Duration::from_secs(30));
    energie::power_off(reason, mode)
}

/// Führt eine Aktion der Oberfläche aus. Einstellungen gelten sofort und stehen in NVS;
/// Aufnahme, Wiedergabe und Sync folgen mit F2 bis F7.
fn apply_action(
    action: Action,
    request: &mut anzeige::Request,
    settings: &EspNvs<esp_idf_svc::nvs::NvsDefault>,
) {
    let saved = match action {
        Action::ToggleRotation => {
            request.rotate_180 = !request.rotate_180;
            settings.set_u8("rotate_180", u8::from(request.rotate_180))
        }
        Action::TogglePowerSwitch => {
            request.power_switch = match request.power_switch {
                PowerSwitch::Button => PowerSwitch::Slider,
                PowerSwitch::Slider => PowerSwitch::Button,
            };
            settings.set_u8(
                "einschalter",
                u8::from(request.power_switch == PowerSwitch::Slider),
            )
        }
        // Wirkt nach dem Neustart; muss zum verbauten Panel passen (anderer Befehlssatz).
        Action::ToggleController => {
            request.controller = match request.controller {
                Controller::Ssd1680 => Controller::Ssd2681,
                Controller::Ssd2681 | Controller::Jd79660 => Controller::Ssd1680,
            };
            settings.set_u8(
                "controller",
                u8::from(request.controller == Controller::Ssd1680),
            )
        }
        Action::ToggleAnnouncements => {
            request.announcements = !request.announcements;
            settings.set_u8("ansagen", u8::from(request.announcements))
        }
        // Aufnahme: `aufnahme::Aufnahme::action`
        Action::StartRecording { .. }
        | Action::StopRecording
        | Action::SetMarker
        | Action::TogglePause
        // Abhaken: Hauptschleife, `daten::mark_done`
        | Action::CompleteTask(_)
        // Hauptschleife, `netz::Netz`
        | Action::Sync
        | Action::StartWifiSetup
        | Action::StartWebView => return,
        other => {
            warn!("Aktion {other:?} ist noch nicht umgesetzt (F4 bis F7)");
            return;
        }
    };
    if let Err(err) = saved {
        warn!("Einstellung nicht gespeichert: {err}");
    }
}

/// Sekunden seit dem Reset (Systemtimer).
/// Kleinster je freier Stapel des aufrufenden Tasks in Byte (Fehlersuche).
pub fn stack_reserve() -> u32 {
    // SAFETY: NULL heißt „aufrufender Task“.
    unsafe { sys::uxTaskGetStackHighWaterMark(core::ptr::null_mut()) }
}

fn uptime_s() -> u32 {
    // SAFETY: Liest nur den Systemtimer.
    let uptime_us = unsafe { sys::esp_timer_get_time() };
    u32::try_from(uptime_us / 1_000_000).unwrap_or(u32::MAX)
}

/// Liest den Steckbrief des vorigen Laufs, falls er gültig ist.
fn read_run_record() -> Option<RunRecord> {
    // SAFETY: Nur der Haupttask greift auf RUN_RECORD zu. Volatile, weil der
    // Inhalt aus dem vorigen Lauf stammt und der Compiler ihn nicht kennt.
    let record = unsafe { core::ptr::read_volatile(&raw const RUN_RECORD) };
    (record.magic == RUN_RECORD_MAGIC && record.uptime_check == !record.uptime_s).then_some(record)
}

/// Schreibt Reset-Grund und Laufzeit seit dem Reset in den RTC-Speicher.
fn write_run_record(reset_reason: sys::esp_reset_reason_t) {
    let uptime_s = uptime_s();
    let record = RunRecord {
        magic: RUN_RECORD_MAGIC,
        reset_reason,
        uptime_s,
        uptime_check: !uptime_s,
    };
    // SAFETY: Nur der Haupttask greift auf RUN_RECORD zu.
    unsafe { core::ptr::write_volatile(&raw mut RUN_RECORD, record) };
}

/// Mittelt `BATTERY_SAMPLES` kalibrierte ADC-Messungen (mV am ADC-Pin).
fn measure_battery_mv<'d, C, M>(
    adc: &AdcDriver<'d, C::AdcUnit>,
    channel: &mut AdcChannelDriver<'d, C, M>,
) -> Result<u16, sys::EspError>
where
    C: esp_idf_svc::hal::adc::AdcChannel,
    M: core::borrow::Borrow<AdcDriver<'d, C::AdcUnit>>,
{
    let mut samples = [0u16; BATTERY_SAMPLES];
    for sample in &mut samples {
        *sample = adc.read(channel)?;
    }
    // Bei BATTERY_SAMPLES > 0 gibt es immer einen Mittelwert.
    Ok(mean_mv(&samples).unwrap_or(0))
}

/// Prüft, ob der Treiber am Pin aus `board.rs` hängt. So bleibt `board.rs`
/// die eine Quelle der Pinbelegung, auch wenn die HAL feste Pin-Typen verlangt.
fn expect_pin(name: &str, actual: u8, expected: sys::gpio_num_t) -> Result<(), sys::EspError> {
    if sys::gpio_num_t::from(actual) == expected {
        Ok(())
    } else {
        log::error!("{name}: Treiber an GPIO{actual}, board.rs verlangt GPIO{expected}");
        Err(sys::EspError::from_infallible::<
            { sys::ESP_ERR_INVALID_ARG as sys::esp_err_t },
        >())
    }
}

/// Schreibt Chip, ESP-IDF-Version, Reset-Grund, Flash und PSRAM ins Log.
fn log_startup(reason: sys::esp_reset_reason_t) {
    info!("Cerebro Firmware {} (F0)", env!("CARGO_PKG_VERSION"));

    // SAFETY: Die Aufrufe lesen nur Systemzustand; die Zeiger stammen von ESP-IDF.
    unsafe {
        let idf = std::ffi::CStr::from_ptr(sys::esp_get_idf_version());
        info!("ESP-IDF {}", idf.to_string_lossy());

        info!("Reset-Grund {reason} ({})", reset_reason_name(reason));

        let mut flash_size: u32 = 0;
        if sys::esp_flash_get_physical_size(std::ptr::null_mut(), &mut flash_size) == sys::ESP_OK {
            info!("Flash physisch {} MB", flash_size / (1024 * 1024));
        }

        let psram = sys::heap_caps_get_total_size(sys::MALLOC_CAP_SPIRAM);
        let internal = sys::heap_caps_get_free_size(sys::MALLOC_CAP_INTERNAL);
        info!(
            "PSRAM gesamt {} KB, interner Heap frei {} KB",
            psram / 1024,
            internal / 1024
        );
    }
}

fn reset_reason_name(reason: sys::esp_reset_reason_t) -> &'static str {
    match reason {
        sys::esp_reset_reason_t_ESP_RST_POWERON => "Einschalten",
        sys::esp_reset_reason_t_ESP_RST_EXT => "externer Reset",
        sys::esp_reset_reason_t_ESP_RST_SW => "Software",
        sys::esp_reset_reason_t_ESP_RST_PANIC => "Panik",
        sys::esp_reset_reason_t_ESP_RST_INT_WDT => "Interrupt-Watchdog",
        sys::esp_reset_reason_t_ESP_RST_TASK_WDT => "Task-Watchdog",
        sys::esp_reset_reason_t_ESP_RST_WDT => "Watchdog",
        sys::esp_reset_reason_t_ESP_RST_DEEPSLEEP => "Deep-Sleep",
        sys::esp_reset_reason_t_ESP_RST_BROWNOUT => "Brownout",
        sys::esp_reset_reason_t_ESP_RST_USB => "USB",
        _ => "sonstiger",
    }
}
