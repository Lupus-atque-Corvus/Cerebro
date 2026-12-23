//! Zustandsautomat der Oberfläche.
//!
//! [`Ui::handle`] nimmt ein Ereignis, ändert den Bildschirm und liefert eine
//! [`Output`]: höchstens eine Rückmeldung (Klick) und höchstens eine Aktion,
//! die die Firmware ausführt. Ob die Aktion gelingt, meldet die Firmware
//! wieder als Ereignis zurück (zum Beispiel [`Event::RecordingStarted`]).

use super::data::{Time, UiData};
use super::input::{Button, Gesture, Press};
use crate::recording::MAX_MARKERS;

/// Einträge je Menüseite: zwei Blöcke zu vier Zeilen.
pub const ROWS_PER_PAGE: usize = 8;
/// Menü und Unterseiten schließen nach so langer Zeit ohne Eingabe.
pub const MENU_TIMEOUT_MS: u64 = 30_000;
/// Meldungen (gespeichert, Fehler) stehen so lange, dann folgt der Start.
/// Großzügig, weil das alte Farbpanel selbst 15 bis 20 s für ein Bild braucht.
pub const MESSAGE_MS: u64 = 30_000;
/// WLAN-Einrichtung und Web-Ansicht stehen so lange, wie der Dienst höchstens läuft (10 min
/// plus Reserve); sonst endet der Dienst, wenn der Bildschirm nach [`MESSAGE_MS`] schließt.
/// Früher endet der Bildschirm mit [`Event::ServiceEnded`] oder einer Taste.
pub const SERVICE_MS: u64 = 11 * 60_000;
/// So lange nach der letzten Eingabe gilt das Gerät als aktiv bedient; dann
/// dürfen Refreshs direkt aufeinander folgen (Auftrag Display, Entscheidungen).
/// Schließt ein Bildschirm, der während aktiver Bedienung geöffnet wurde, von
/// selbst (Menü-Timeout, Meldung), zählt das ebenfalls als Bedienung: Der
/// Start-Bildschirm erscheint dann sofort und nicht erst nach 180 s. Ebenso das Ende einer
/// Aufnahme oder eines Dienstes, auf das jemand wartet.
pub const ACTIVE_MS: u64 = 30_000;

/// Einträge der Einstellungsseite.
pub const SETTINGS_ITEMS: usize = 5;

/// Fehler, die als Meldung erscheinen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// Keine microSD-Karte.
    NoCard,
    /// Karte voll.
    CardFull,
    /// Kein WLAN, wo es gebraucht wird.
    NoWifi,
    /// Sonstiger Fehler.
    Other,
}

/// Inhalt einer Meldung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    /// Aufnahme gespeichert.
    Saved,
    /// Fehler.
    Error(ErrorKind),
    /// Synchronisierung gestartet.
    SyncStarted,
    /// WLAN-Einrichtungsportal gestartet.
    WifiSetup,
    /// Web-Ansicht gestartet: Adresse und PIN erscheinen, sobald der Server läuft.
    WebView,
}

impl MessageKind {
    /// Meldung eines Dienstes, der selbst endet (Einrichtung, Web-Ansicht).
    const fn is_service(self) -> bool {
        matches!(self, Self::WifiSetup | Self::WebView)
    }
}

/// Eintrag im Menü.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    /// Plugin mit Index in [`UiData::plugins`].
    Plugin(usize),
    /// Aufgabenliste.
    Tasks,
    /// Jetzt synchronisieren.
    Sync,
    /// WLAN-Einrichtung.
    Wifi,
    /// Web-Ansicht im Heimnetz.
    Web,
    /// Einstellungen.
    Settings,
    /// Info.
    Info,
}

/// Feste Einträge nach den Plugins.
const SYSTEM_ITEMS: [MenuItem; 6] = [
    MenuItem::Tasks,
    MenuItem::Sync,
    MenuItem::Wifi,
    MenuItem::Web,
    MenuItem::Settings,
    MenuItem::Info,
];

/// Anzahl der Menüeinträge.
#[must_use]
pub fn menu_len(data: &UiData<'_>) -> usize {
    data.plugins.len() + SYSTEM_ITEMS.len()
}

/// Menüeintrag an Position `index`.
#[must_use]
pub fn menu_item(data: &UiData<'_>, index: usize) -> MenuItem {
    let plugins = data.plugins.len();
    if index < plugins {
        MenuItem::Plugin(index)
    } else {
        SYSTEM_ITEMS[(index - plugins).min(SYSTEM_ITEMS.len() - 1)]
    }
}

/// Eintrag der Einstellungsseite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsItem {
    /// Anzeige drehen.
    Rotation,
    /// Einschalter Taster oder Schieber.
    PowerSwitch,
    /// Ansagen an oder aus.
    Announcements,
    /// Display-Controller.
    Controller,
    /// Zurück zum Menü.
    Back,
}

/// Eintrag der Einstellungsseite an Position `index`.
#[must_use]
pub const fn settings_item(index: usize) -> SettingsItem {
    match index {
        0 => SettingsItem::Rotation,
        1 => SettingsItem::PowerSwitch,
        2 => SettingsItem::Announcements,
        3 => SettingsItem::Controller,
        _ => SettingsItem::Back,
    }
}

/// Bildschirm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Start: Datum, nächster Eintrag, Briefing.
    Start,
    /// Menü mit ausgewähltem Eintrag.
    Menu {
        /// Index des ausgewählten Eintrags.
        selected: usize,
    },
    /// Aufnahme läuft. Wird einmal beim Start gezeichnet, kein Zähler.
    Recording {
        /// Index des Plugins.
        plugin: usize,
        /// Startzeit.
        started: Time,
        /// Pausiert.
        paused: bool,
        /// Gesetzte Marker, als Quittung auf dem Display (Klick und Motor stören das Mikrofon).
        markers: usize,
    },
    /// Kurze Meldung, danach Start.
    Message(MessageKind),
    /// Aufgabenliste.
    Tasks {
        /// Index der ausgewählten Aufgabe.
        selected: usize,
    },
    /// Einstellungen.
    Settings {
        /// Index des ausgewählten Eintrags.
        selected: usize,
    },
    /// Info.
    Info,
}

/// Welches Briefing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Briefing {
    /// Tagesbriefing.
    Day,
    /// Wochenbriefing.
    Week,
}

/// Aufgabe für die Firmware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Aufnahme starten. `once`: nur diesmal mit diesem Plugin.
    StartRecording {
        /// Index des Plugins.
        plugin: usize,
        /// Nur für diese Aufnahme, danach gilt wieder das Standard-Plugin.
        once: bool,
    },
    /// Aufnahme beenden und speichern.
    StopRecording,
    /// Marker setzen.
    SetMarker,
    /// Aufgabe mit diesem Index in [`UiData::tasks`] abhaken.
    CompleteTask(usize),
    /// Pause umschalten.
    TogglePause,
    /// Plugin als Standard setzen.
    SetDefaultPlugin(usize),
    /// Briefing abspielen.
    PlayBriefing(Briefing),
    /// Status ansagen (Akku, wartende Aufnahmen, WLAN).
    AnnounceStatus,
    /// Menüeintrag ansagen (nur mit eingeschalteten Ansagen).
    Announce(MenuItem),
    /// Jetzt synchronisieren.
    Sync,
    /// WLAN-Einrichtungsportal starten.
    StartWifiSetup,
    /// Web-Ansicht starten: WLAN, Server, PIN.
    StartWebView,
    /// Anzeige drehen umschalten.
    ToggleRotation,
    /// Einschaltlogik umschalten.
    TogglePowerSwitch,
    /// Ansagen umschalten.
    ToggleAnnouncements,
    /// Display-Controller umschalten (wirkt nach Neustart).
    ToggleController,
}

/// Sofortige Rückmeldung auf einen Tastendruck, weil das Bild nachläuft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    /// Kurzer Klick-Ton oder 20 ms Vibration, je nach Einstellung der Firmware.
    /// Während einer Aufnahme gibt es keinen Klick: Ton und Motor wären im
    /// Mikrofon (Spezifikation 3.3); dort gelten die LED-Muster.
    Click,
}

/// Ergebnis eines Ereignisses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// Rückmeldung.
    pub feedback: Option<Feedback>,
    /// Aktion.
    pub action: Option<Action>,
}

impl Output {
    const fn click(action: Option<Action>) -> Self {
        Self {
            feedback: Some(Feedback::Click),
            action,
        }
    }
}

/// Ereignis für die Oberfläche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Tastengeste.
    Gesture(Gesture),
    /// Zeit vergeht; regelmäßig schicken, damit Zeitgrenzen greifen.
    Tick,
    /// Die Firmware hat eine Aufnahme gestartet.
    RecordingStarted {
        /// Index des Plugins.
        plugin: usize,
        /// Startzeit.
        started: Time,
    },
    /// Die Aufnahme ist gespeichert.
    RecordingSaved,
    /// Eine Aktion ist gescheitert.
    Failed(ErrorKind),
    /// Einrichtung oder Web-Ansicht ist zu Ende (Zeit, gespeichert, Aufnahme).
    ServiceEnded,
}

/// Zustand der Oberfläche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ui {
    screen: Screen,
    /// Zeitpunkt der letzten Eingabe, `None` vor der ersten.
    last_input_ms: Option<u64>,
    /// Zeitpunkt der letzten Bedienung: Eingabe oder selbsttätiges Schließen
    /// eines Bildschirms, der während der Bedienung geöffnet wurde.
    last_activity_ms: Option<u64>,
    /// Seit wann der aktuelle Bildschirm gilt.
    entered_ms: u64,
    /// Ob der aktuelle Bildschirm während aktiver Bedienung geöffnet wurde.
    entered_active: bool,
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

/// Nächster Index beim Blättern mit Umlauf. Eine Auswahl hinter dem Ende
/// (Liste ist geschrumpft) gilt als letzter Eintrag, wie in der Anzeige.
const fn step(selected: usize, len: usize, down: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let selected = if selected >= len { len - 1 } else { selected };
    if down {
        (selected + 1) % len
    } else if selected == 0 {
        len - 1
    } else {
        selected - 1
    }
}

/// Blättern mit HOCH oder RUNTER; schnelles zweimaliges Drücken blättert zwei Schritte.
const fn steps(selected: usize, len: usize, gesture: Gesture) -> usize {
    let down = matches!(gesture.button, Button::Down);
    let next = step(selected, len, down);
    if matches!(gesture.press, Press::Double) {
        step(next, len, down)
    } else {
        next
    }
}

impl Ui {
    /// Start-Bildschirm, keine Eingabe bisher.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            screen: Screen::Start,
            last_input_ms: None,
            last_activity_ms: None,
            entered_ms: 0,
            entered_active: false,
        }
    }

    /// Aktueller Bildschirm.
    #[must_use]
    pub const fn screen(&self) -> Screen {
        self.screen
    }

    /// Ob das Gerät gerade aktiv bedient wird: Menü oder Unterseite offen,
    /// oder die letzte Bedienung liegt weniger als [`ACTIVE_MS`] zurück
    /// (siehe dort).
    #[must_use]
    pub fn is_active(&self, now_ms: u64) -> bool {
        let menu_open = matches!(
            self.screen,
            Screen::Menu { .. } | Screen::Tasks { .. } | Screen::Settings { .. } | Screen::Info
        );
        let recent = self
            .last_activity_ms
            .is_some_and(|t| now_ms.saturating_sub(t) < ACTIVE_MS);
        menu_open || recent
    }

    /// Wie [`Self::is_active`], aber nur aus echten Eingaben und offenem Menü.
    /// Ein selbsttätiges Schließen zählt hier nicht, sonst könnten Meldungen
    /// aus dem Hintergrund die Bedienung ohne jede Eingabe endlos verlängern.
    fn input_active(&self, now_ms: u64) -> bool {
        let menu_open = matches!(
            self.screen,
            Screen::Menu { .. } | Screen::Tasks { .. } | Screen::Settings { .. } | Screen::Info
        );
        let recent = self
            .last_input_ms
            .is_some_and(|t| now_ms.saturating_sub(t) < ACTIVE_MS);
        menu_open || recent
    }

    fn enter(&mut self, screen: Screen, now_ms: u64) {
        if screen != self.screen {
            self.entered_active = self.input_active(now_ms);
            self.screen = screen;
            self.entered_ms = now_ms;
        }
    }

    /// Meldung über das Ergebnis. Endet damit eine Aufnahme oder ein Dienst, zählt das als
    /// Bedienung, auch lange nach der letzten Taste: Sonst zeigte das Display bis zu 180 s
    /// „REC“, obwohl nichts mehr aufgenommen wird. Meldungen aus dem Hintergrund zählen nicht.
    fn enter_result(&mut self, kind: MessageKind, now_ms: u64) {
        let awaited = match self.screen {
            Screen::Recording { .. } => true,
            Screen::Message(kind) => kind.is_service(),
            _ => false,
        };
        self.enter(Screen::Message(kind), now_ms);
        if awaited {
            self.last_activity_ms = Some(now_ms);
            self.entered_active = true;
        }
    }

    /// Selbsttätige Rückkehr zum Start nach Menü-Timeout oder Meldung.
    fn close_to_start(&mut self, now_ms: u64) {
        if self.entered_active {
            self.last_activity_ms = Some(now_ms);
        }
        self.enter(Screen::Start, now_ms);
    }

    /// Verarbeitet ein Ereignis.
    pub fn handle(&mut self, event: Event, now_ms: u64, data: &UiData<'_>) -> Output {
        match event {
            Event::Gesture(gesture) => {
                self.last_input_ms = Some(now_ms);
                self.last_activity_ms = Some(now_ms);
                self.on_gesture(gesture, now_ms, data)
            }
            Event::Tick => {
                self.on_tick(now_ms);
                Output::default()
            }
            Event::RecordingStarted { plugin, started } => {
                self.enter(
                    Screen::Recording {
                        plugin,
                        started,
                        paused: false,
                        markers: 0,
                    },
                    now_ms,
                );
                Output::default()
            }
            Event::RecordingSaved => {
                self.enter_result(MessageKind::Saved, now_ms);
                Output::default()
            }
            Event::Failed(kind) => {
                self.enter_result(MessageKind::Error(kind), now_ms);
                Output::default()
            }
            Event::ServiceEnded => {
                if matches!(self.screen, Screen::Message(kind) if kind.is_service()) {
                    self.close_to_start(now_ms);
                }
                Output::default()
            }
        }
    }

    fn on_tick(&mut self, now_ms: u64) {
        match self.screen {
            Screen::Menu { .. } | Screen::Tasks { .. } | Screen::Settings { .. } | Screen::Info => {
                let since = self.last_input_ms.unwrap_or(self.entered_ms);
                if now_ms.saturating_sub(since) >= MENU_TIMEOUT_MS {
                    self.close_to_start(now_ms);
                }
            }
            Screen::Message(kind) => {
                let limit = if kind.is_service() {
                    SERVICE_MS
                } else {
                    MESSAGE_MS
                };
                if now_ms.saturating_sub(self.entered_ms) >= limit {
                    self.close_to_start(now_ms);
                }
            }
            Screen::Start | Screen::Recording { .. } => {}
        }
    }

    fn on_gesture(&mut self, gesture: Gesture, now_ms: u64, data: &UiData<'_>) -> Output {
        match self.screen {
            Screen::Start => self.on_start(gesture, now_ms, data),
            Screen::Menu { selected } => self.on_menu(gesture, selected, now_ms, data),
            Screen::Recording {
                plugin,
                started,
                paused,
                markers,
            } => self.on_recording(gesture, plugin, started, paused, markers, now_ms),
            Screen::Message(_) => {
                self.enter(Screen::Start, now_ms);
                Output::click(None)
            }
            Screen::Tasks { selected } => match gesture.button {
                Button::Up | Button::Down => {
                    let next = steps(selected, data.tasks.len(), gesture);
                    self.enter(Screen::Tasks { selected: next }, now_ms);
                    Output::click(None)
                }
                Button::Rec if gesture.press == Press::Long && !data.tasks.is_empty() => {
                    Output::click(Some(Action::CompleteTask(
                        selected.min(data.tasks.len() - 1),
                    )))
                }
                Button::Rec => {
                    self.back_to_menu(MenuItem::Tasks, now_ms, data);
                    Output::click(None)
                }
            },
            Screen::Settings { selected } => self.on_settings(gesture, selected, now_ms, data),
            Screen::Info => {
                self.back_to_menu(MenuItem::Info, now_ms, data);
                Output::click(None)
            }
        }
    }

    fn back_to_menu(&mut self, item: MenuItem, now_ms: u64, data: &UiData<'_>) {
        let selected = (0..menu_len(data))
            .find(|&i| menu_item(data, i) == item)
            .unwrap_or(0);
        self.enter(Screen::Menu { selected }, now_ms);
    }

    /// Ruhezustand, Gesten laut Spezifikation 3.2.
    fn on_start(&mut self, gesture: Gesture, now_ms: u64, data: &UiData<'_>) -> Output {
        let action = match (gesture.button, gesture.press) {
            (Button::Rec, Press::Short) => Some(Action::StartRecording {
                plugin: data.default_plugin,
                once: false,
            }),
            (Button::Up, Press::Short) => Some(Action::PlayBriefing(Briefing::Day)),
            (Button::Up, Press::Double) => Some(Action::PlayBriefing(Briefing::Week)),
            (Button::Up, Press::Long) => Some(Action::Sync),
            (Button::Down, Press::Short) => {
                self.enter(Screen::Menu { selected: 0 }, now_ms);
                return Output::click(self.announce(0, data));
            }
            (Button::Down, Press::Long) => Some(Action::AnnounceStatus),
            // REC halten (Frage per Push-to-talk) braucht Halten und Loslassen
            // und kommt mit der Gestenerkennung in F1.
            (Button::Rec, Press::Long | Press::Double) | (Button::Down, Press::Double) => None,
        };
        Output::click(action)
    }

    fn announce(&self, selected: usize, data: &UiData<'_>) -> Option<Action> {
        data.settings
            .announcements
            .then(|| Action::Announce(menu_item(data, selected)))
    }

    fn on_menu(
        &mut self,
        gesture: Gesture,
        selected: usize,
        now_ms: u64,
        data: &UiData<'_>,
    ) -> Output {
        let len = menu_len(data);
        let selected = selected.min(len.saturating_sub(1));
        match (gesture.button, gesture.press) {
            (Button::Up | Button::Down, _) => {
                let next = steps(selected, len, gesture);
                self.enter(Screen::Menu { selected: next }, now_ms);
                Output::click(self.announce(next, data))
            }
            (Button::Rec, Press::Long) => match menu_item(data, selected) {
                MenuItem::Plugin(i) => Output::click(Some(Action::SetDefaultPlugin(i))),
                _ => Output::click(None),
            },
            (Button::Rec, _) => {
                let action = match menu_item(data, selected) {
                    MenuItem::Plugin(i) => Some(Action::StartRecording {
                        plugin: i,
                        once: i != data.default_plugin,
                    }),
                    MenuItem::Tasks => {
                        self.enter(Screen::Tasks { selected: 0 }, now_ms);
                        None
                    }
                    MenuItem::Sync => {
                        self.enter(Screen::Message(MessageKind::SyncStarted), now_ms);
                        Some(Action::Sync)
                    }
                    MenuItem::Wifi => {
                        self.enter(Screen::Message(MessageKind::WifiSetup), now_ms);
                        Some(Action::StartWifiSetup)
                    }
                    MenuItem::Web => {
                        self.enter(Screen::Message(MessageKind::WebView), now_ms);
                        Some(Action::StartWebView)
                    }
                    MenuItem::Settings => {
                        self.enter(Screen::Settings { selected: 0 }, now_ms);
                        None
                    }
                    MenuItem::Info => {
                        self.enter(Screen::Info, now_ms);
                        None
                    }
                };
                Output::click(action)
            }
        }
    }

    /// Während der Aufnahme: kein Klick (Mikrofon), Gesten laut Spezifikation 3.2.
    fn on_recording(
        &mut self,
        gesture: Gesture,
        plugin: usize,
        started: Time,
        paused: bool,
        markers: usize,
        now_ms: u64,
    ) -> Output {
        let action = match (gesture.button, gesture.press) {
            (Button::Rec, Press::Short) => Some(Action::StopRecording),
            // Nur quittieren, was `recording::Session::mark` auch speichert.
            (Button::Up, Press::Short | Press::Double) if !paused && markers < MAX_MARKERS => {
                self.enter(
                    Screen::Recording {
                        plugin,
                        started,
                        paused,
                        markers: markers + 1,
                    },
                    now_ms,
                );
                Some(Action::SetMarker)
            }
            (Button::Down, Press::Short) => {
                self.enter(
                    Screen::Recording {
                        plugin,
                        started,
                        paused: !paused,
                        markers,
                    },
                    now_ms,
                );
                Some(Action::TogglePause)
            }
            _ => None,
        };
        Output {
            feedback: None,
            action,
        }
    }

    fn on_settings(
        &mut self,
        gesture: Gesture,
        selected: usize,
        now_ms: u64,
        data: &UiData<'_>,
    ) -> Output {
        match gesture.button {
            Button::Up | Button::Down => {
                let next = steps(selected, SETTINGS_ITEMS, gesture);
                self.enter(Screen::Settings { selected: next }, now_ms);
                Output::click(None)
            }
            Button::Rec => {
                let action = match settings_item(selected) {
                    SettingsItem::Rotation => Some(Action::ToggleRotation),
                    SettingsItem::PowerSwitch => Some(Action::TogglePowerSwitch),
                    SettingsItem::Announcements => Some(Action::ToggleAnnouncements),
                    SettingsItem::Controller => Some(Action::ToggleController),
                    SettingsItem::Back => {
                        self.back_to_menu(MenuItem::Settings, now_ms, data);
                        None
                    }
                };
                Output::click(action)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::data::{Controller, Header, Info, Plugin, PowerSwitch, Settings, Task};

    const PLUGINS: [Plugin<'static>; 3] = [
        Plugin { name: "Auto" },
        Plugin {
            name: "Einkaufsliste",
        },
        Plugin {
            name: "Trainingslog",
        },
    ];
    const TASKS: [Task<'static>; 2] = [
        Task {
            text: "Milch kaufen",
            due: None,
        },
        Task {
            text: "Zahnarzt anrufen",
            due: None,
        },
    ];

    fn data(announcements: bool) -> UiData<'static> {
        UiData {
            header: Header {
                battery_percent: Some(80),
                wifi: true,
                pending: 0,
                stand: None,
            },
            today: None,
            next: None,
            briefing: "",
            plugins: &PLUGINS,
            default_plugin: 0,
            tasks: &TASKS,
            settings: Settings {
                rotate_180: false,
                power_switch: PowerSwitch::Button,
                announcements,
                controller: Controller::Jd79660,
            },
            info: Info {
                firmware: "0.1.0",
                free_heap_kb: 300,
                ip: None,
                host: None,
                setup: None,
                web: None,
            },
        }
    }

    fn press(ui: &mut Ui, button: Button, now: u64) -> Output {
        ui.handle(Event::Gesture(Gesture::short(button)), now, &data(false))
    }

    #[test]
    fn rec_short_on_start_records_with_default_plugin() {
        let mut ui = Ui::new();
        let out = press(&mut ui, Button::Rec, 0);
        assert_eq!(out.feedback, Some(Feedback::Click));
        assert_eq!(
            out.action,
            Some(Action::StartRecording {
                plugin: 0,
                once: false
            })
        );
        // Der Bildschirm wechselt erst, wenn die Firmware den Start meldet.
        assert_eq!(ui.screen(), Screen::Start);
        ui.handle(
            Event::RecordingStarted {
                plugin: 0,
                started: Time::new(9, 15),
            },
            100,
            &data(false),
        );
        assert!(matches!(ui.screen(), Screen::Recording { plugin: 0, .. }));
    }

    #[test]
    fn start_gestures_follow_spec() {
        let d = data(false);
        let mut ui = Ui::new();
        let cases = [
            (
                Gesture::short(Button::Up),
                Some(Action::PlayBriefing(Briefing::Day)),
            ),
            (
                Gesture::double(Button::Up),
                Some(Action::PlayBriefing(Briefing::Week)),
            ),
            (Gesture::long(Button::Up), Some(Action::Sync)),
            (Gesture::long(Button::Down), Some(Action::AnnounceStatus)),
            (Gesture::long(Button::Rec), None),
        ];
        for (gesture, expected) in cases {
            let out = ui.handle(Event::Gesture(gesture), 0, &d);
            assert_eq!(out.action, expected, "{gesture:?}");
            assert_eq!(ui.screen(), Screen::Start);
        }
    }

    #[test]
    fn menu_scrolls_with_wraparound() {
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        assert_eq!(ui.screen(), Screen::Menu { selected: 0 });
        press(&mut ui, Button::Up, 1);
        // 3 Plugins + 6 feste Einträge, Umlauf auf den letzten.
        assert_eq!(ui.screen(), Screen::Menu { selected: 8 });
        press(&mut ui, Button::Down, 2);
        assert_eq!(ui.screen(), Screen::Menu { selected: 0 });
        assert_eq!(menu_item(&data(false), 8), MenuItem::Info);
        assert_eq!(menu_item(&data(false), 3), MenuItem::Tasks);
    }

    #[test]
    fn menu_announces_only_when_enabled() {
        let mut ui = Ui::new();
        let out = ui.handle(Event::Gesture(Gesture::short(Button::Down)), 0, &data(true));
        assert_eq!(out.action, Some(Action::Announce(MenuItem::Plugin(0))));
        let out = ui.handle(Event::Gesture(Gesture::short(Button::Down)), 1, &data(true));
        assert_eq!(out.action, Some(Action::Announce(MenuItem::Plugin(1))));
        let mut quiet = Ui::new();
        let out = press(&mut quiet, Button::Down, 0);
        assert_eq!(out.action, None);
    }

    #[test]
    fn menu_rec_short_records_once_and_rec_long_sets_default() {
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        press(&mut ui, Button::Down, 1);
        let out = press(&mut ui, Button::Rec, 2);
        assert_eq!(
            out.action,
            Some(Action::StartRecording {
                plugin: 1,
                once: true
            })
        );
        let out = ui.handle(Event::Gesture(Gesture::long(Button::Rec)), 3, &data(false));
        assert_eq!(out.action, Some(Action::SetDefaultPlugin(1)));
    }

    #[test]
    fn menu_closes_after_timeout() {
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 1_000);
        ui.handle(Event::Tick, 1_000 + MENU_TIMEOUT_MS - 1, &data(false));
        assert!(matches!(ui.screen(), Screen::Menu { .. }));
        ui.handle(Event::Tick, 1_000 + MENU_TIMEOUT_MS, &data(false));
        assert_eq!(ui.screen(), Screen::Start);
    }

    #[test]
    fn submenus_and_back() {
        let d = data(false);
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        // Zu „Einstellungen“ (Index 7) blättern.
        for t in 1..=7 {
            press(&mut ui, Button::Down, t);
        }
        assert_eq!(menu_item(&d, 7), MenuItem::Settings);
        press(&mut ui, Button::Rec, 10);
        assert_eq!(ui.screen(), Screen::Settings { selected: 0 });
        assert_eq!(
            press(&mut ui, Button::Rec, 11).action,
            Some(Action::ToggleRotation)
        );
        press(&mut ui, Button::Up, 12);
        assert_eq!(ui.screen(), Screen::Settings { selected: 4 });
        press(&mut ui, Button::Rec, 13);
        assert_eq!(ui.screen(), Screen::Menu { selected: 7 });
        // Info: jede Taste führt zurück.
        press(&mut ui, Button::Down, 14);
        press(&mut ui, Button::Rec, 15);
        assert_eq!(ui.screen(), Screen::Info);
        press(&mut ui, Button::Up, 16);
        assert_eq!(ui.screen(), Screen::Menu { selected: 8 });
    }

    #[test]
    fn tasks_scroll_and_return() {
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        for t in 1..=3 {
            press(&mut ui, Button::Down, t);
        }
        press(&mut ui, Button::Rec, 4);
        assert_eq!(ui.screen(), Screen::Tasks { selected: 0 });
        press(&mut ui, Button::Down, 5);
        assert_eq!(ui.screen(), Screen::Tasks { selected: 1 });
        press(&mut ui, Button::Down, 6);
        assert_eq!(ui.screen(), Screen::Tasks { selected: 0 });
        press(&mut ui, Button::Rec, 7);
        assert_eq!(ui.screen(), Screen::Menu { selected: 3 });
    }

    #[test]
    fn rec_long_completes_the_selected_task() {
        let long = Event::Gesture(Gesture {
            button: Button::Rec,
            press: Press::Long,
        });
        let mut ui = Ui::new();
        // Liste ist seit der Auswahl geschrumpft: Es gilt der letzte Eintrag, wie in der Anzeige.
        ui.enter(Screen::Tasks { selected: 5 }, 0);
        let out = ui.handle(long, 1, &data(false));
        assert_eq!(out.action, Some(Action::CompleteTask(1)));
        assert!(matches!(ui.screen(), Screen::Tasks { .. }));
        // Leere Liste: zurück ins Menü.
        let mut empty = data(false);
        empty.tasks = &[];
        assert_eq!(ui.handle(long, 2, &empty).action, None);
        assert!(matches!(ui.screen(), Screen::Menu { .. }));
    }

    #[test]
    fn recording_has_no_click_and_pause_redraws() {
        let mut ui = Ui::new();
        ui.handle(
            Event::RecordingStarted {
                plugin: 2,
                started: Time::new(14, 32),
            },
            0,
            &data(false),
        );
        let out = press(&mut ui, Button::Up, 1);
        assert_eq!(out.feedback, None);
        assert_eq!(out.action, Some(Action::SetMarker));
        let out = press(&mut ui, Button::Down, 2);
        assert_eq!(out.action, Some(Action::TogglePause));
        // In der Pause wird kein Marker gespeichert, also auch keiner gezählt.
        assert_eq!(press(&mut ui, Button::Up, 2).action, None);
        assert!(matches!(
            ui.screen(),
            Screen::Recording {
                paused: true,
                markers: 1,
                ..
            }
        ));
        assert_eq!(
            press(&mut ui, Button::Rec, 3).action,
            Some(Action::StopRecording)
        );
        ui.handle(Event::RecordingSaved, 4, &data(false));
        assert_eq!(ui.screen(), Screen::Message(MessageKind::Saved));
    }

    #[test]
    fn message_returns_to_start() {
        let mut ui = Ui::new();
        ui.handle(Event::Failed(ErrorKind::NoCard), 0, &data(false));
        ui.handle(Event::Tick, MESSAGE_MS - 1, &data(false));
        assert_eq!(
            ui.screen(),
            Screen::Message(MessageKind::Error(ErrorKind::NoCard))
        );
        ui.handle(Event::Tick, MESSAGE_MS, &data(false));
        assert_eq!(ui.screen(), Screen::Start);
    }

    #[test]
    fn web_view_stays_until_the_service_ends() {
        let d = data(false);
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        // 3 Plugins, dann Aufgaben, Synchronisieren, WLAN, Web-Ansicht (Index 6).
        for t in 1..=6 {
            press(&mut ui, Button::Down, t);
        }
        assert_eq!(menu_item(&d, 5), MenuItem::Wifi);
        assert_eq!(menu_item(&d, 6), MenuItem::Web);
        let out = press(&mut ui, Button::Rec, 10);
        assert_eq!(out.action, Some(Action::StartWebView));
        assert_eq!(ui.screen(), Screen::Message(MessageKind::WebView));
        // Länger als eine gewöhnliche Meldung.
        ui.handle(Event::Tick, 10 + MESSAGE_MS * 3, &d);
        assert_eq!(ui.screen(), Screen::Message(MessageKind::WebView));
        // Das Ende des Dienstes schließt den Bildschirm.
        ui.handle(Event::ServiceEnded, 10 + MESSAGE_MS * 4, &d);
        assert_eq!(ui.screen(), Screen::Start);
        // Ohne Dienst bewirkt das Ereignis nichts, auch nicht auf anderen Meldungen.
        ui.handle(Event::Failed(ErrorKind::NoCard), 1_000_000, &d);
        ui.handle(Event::ServiceEnded, 1_000_001, &d);
        assert_eq!(
            ui.screen(),
            Screen::Message(MessageKind::Error(ErrorKind::NoCard))
        );
    }

    #[test]
    fn wifi_setup_message_outlasts_a_normal_message_but_not_the_service() {
        let d = data(false);
        let mut ui = Ui::new();
        ui.handle(Event::Tick, 0, &d);
        ui.enter(Screen::Message(MessageKind::WifiSetup), 0);
        ui.handle(Event::Tick, MESSAGE_MS * 2, &d);
        assert_eq!(ui.screen(), Screen::Message(MessageKind::WifiSetup));
        ui.handle(Event::Tick, SERVICE_MS, &d);
        assert_eq!(ui.screen(), Screen::Start);
    }

    #[test]
    fn active_while_menu_open_or_shortly_after_input() {
        let mut ui = Ui::new();
        assert!(!ui.is_active(0));
        press(&mut ui, Button::Up, 1_000);
        assert!(ui.is_active(1_000 + ACTIVE_MS - 1));
        assert!(!ui.is_active(1_000 + ACTIVE_MS));
        press(&mut ui, Button::Down, 100_000);
        assert!(ui.is_active(10_000_000), "Menü offen");
    }

    #[test]
    fn timeout_return_counts_as_activity() {
        let d = data(false);
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 1_000);
        let closed = 1_000 + MENU_TIMEOUT_MS;
        ui.handle(Event::Tick, closed, &d);
        assert_eq!(ui.screen(), Screen::Start);
        // Der Start darf sofort gezeichnet werden, das Menü bleibt nicht stehen.
        assert!(ui.is_active(closed));
        assert!(!ui.is_active(closed + ACTIVE_MS));

        // Meldung nach gespeicherter Aufnahme (REC gedrückt): ebenso.
        press(&mut ui, Button::Rec, 200_000);
        ui.handle(Event::RecordingSaved, 201_000, &d);
        ui.handle(Event::Tick, 201_000 + MESSAGE_MS, &d);
        assert_eq!(ui.screen(), Screen::Start);
        assert!(ui.is_active(201_000 + MESSAGE_MS));
    }

    #[test]
    fn end_of_recording_shows_at_once_long_after_the_last_key() {
        let d = data(false);
        let mut ui = Ui::new();
        press(&mut ui, Button::Rec, 0);
        let started = Event::RecordingStarted {
            plugin: 0,
            started: Time::new(9, 0),
        };
        ui.handle(started, 100, &d);
        // Höchstdauer des Plugins nach 60 s: „Gesichert“ und danach der Start erscheinen sofort.
        ui.handle(Event::RecordingSaved, 60_000, &d);
        assert!(ui.is_active(60_000));
        ui.handle(Event::Tick, 60_000 + MESSAGE_MS, &d);
        assert_eq!(ui.screen(), Screen::Start);
        assert!(ui.is_active(60_000 + MESSAGE_MS));
    }

    #[test]
    fn double_press_counts_as_two_steps_and_one_marker() {
        let d = data(false);
        let mut ui = Ui::new();
        let double = Event::Gesture(Gesture {
            button: Button::Up,
            press: Press::Double,
        });
        press(&mut ui, Button::Down, 0);
        ui.handle(double, 1, &d);
        assert_eq!(ui.screen(), Screen::Menu { selected: 7 });
        let started = Event::RecordingStarted {
            plugin: 0,
            started: Time::new(9, 0),
        };
        ui.handle(started, 2, &d);
        assert_eq!(ui.handle(double, 3, &d).action, Some(Action::SetMarker));
    }

    #[test]
    fn background_message_stays_idle() {
        let d = data(false);
        let mut ui = Ui::new();
        // Fehler ohne vorherige Eingabe, etwa beim stündlichen Sync.
        ui.handle(Event::Failed(ErrorKind::NoWifi), 500_000, &d);
        assert!(!ui.is_active(500_000));
        ui.handle(Event::Tick, 500_000 + MESSAGE_MS, &d);
        assert_eq!(ui.screen(), Screen::Start);
        assert!(!ui.is_active(500_000 + MESSAGE_MS));
    }

    #[test]
    fn background_messages_do_not_chain_activity() {
        let d = data(false);
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        ui.handle(Event::Tick, MENU_TIMEOUT_MS, &d);
        assert!(ui.is_active(MENU_TIMEOUT_MS));
        // Hintergrundfehler kurz nach dem Timeout, letzte Taste 50 s her.
        ui.handle(Event::Failed(ErrorKind::NoWifi), 50_000, &d);
        ui.handle(Event::Tick, 50_000 + MESSAGE_MS, &d);
        assert_eq!(ui.screen(), Screen::Start);
        assert!(!ui.is_active(50_000 + MESSAGE_MS));
    }

    #[test]
    fn selection_is_clamped_when_tasks_shrink() {
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        for t in 1..=3 {
            press(&mut ui, Button::Down, t);
        }
        press(&mut ui, Button::Rec, 4);
        let mut long = data(false);
        let many = [Task {
            text: "x",
            due: None,
        }; 10];
        long.tasks = &many;
        for t in 5..12 {
            ui.handle(Event::Gesture(Gesture::short(Button::Down)), t, &long);
        }
        assert_eq!(ui.screen(), Screen::Tasks { selected: 7 });
        // Die Liste schrumpft auf 2; die Anzeige markiert den letzten Eintrag.
        let out = press(&mut ui, Button::Up, 20);
        assert_eq!(out.feedback, Some(Feedback::Click));
        assert_eq!(ui.screen(), Screen::Tasks { selected: 0 });
    }

    #[test]
    fn selection_is_clamped_when_menu_shrinks() {
        let mut ui = Ui::new();
        press(&mut ui, Button::Down, 0);
        press(&mut ui, Button::Up, 1);
        assert_eq!(ui.screen(), Screen::Menu { selected: 8 });
        let mut small = data(false);
        small.plugins = &PLUGINS[..1];
        // Nur noch 7 Einträge; RUNTER vom (geklemmten) letzten führt zum ersten.
        ui.handle(Event::Gesture(Gesture::short(Button::Down)), 2, &small);
        assert_eq!(ui.screen(), Screen::Menu { selected: 0 });
    }
}
