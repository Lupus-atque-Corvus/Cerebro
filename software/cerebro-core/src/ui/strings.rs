//! Alle festen Texte der Oberfläche an einer Stelle (derzeit nur Deutsch).
//!
//! Für weitere Sprachen (Spezifikation Nr. 7) genügt später eine zweite Konstante
//! vom Typ [`Texts`] und die Auswahl in `render.rs`.

/// Feste Texte eines Bildschirms oder Elements, nach Sprache gebündelt.
pub struct Texts {
    /// Statuszeile: Präfix vor der Uhrzeit.
    pub stand: &'static str,
    /// Start: Uhr nicht gestellt.
    pub clock_unset: &'static str,
    /// Start: nichts geplant.
    pub nothing_planned: &'static str,
    /// Etikett Termin.
    pub tag_appointment: &'static str,
    /// Etikett Aufgabe.
    pub tag_task: &'static str,
    /// Etikett ohne nächsten Eintrag.
    pub tag_next_none: &'static str,
    /// Etikett Briefing.
    pub tag_briefing: &'static str,
    /// Start: kein Briefing.
    pub no_briefing: &'static str,
    /// Taste: Briefing.
    pub key_briefing: &'static str,
    /// Taste und Listentitel: Menü.
    pub key_menu: &'static str,
    /// Taste: Aufnahme.
    pub key_record: &'static str,
    /// Taste: wählen.
    pub key_select: &'static str,
    /// Taste: öffnen.
    pub key_open: &'static str,
    /// Taste: umschalten.
    pub key_toggle: &'static str,
    /// Taste: zurück.
    pub key_back: &'static str,
    /// Taste: beenden.
    pub key_end: &'static str,
    /// Taste: zum Start.
    pub key_to_start: &'static str,
    /// Wort vor „n/m“ in Listen.
    pub page: &'static str,
    /// Menü: Aufgaben.
    pub menu_tasks: &'static str,
    /// Menü: Synchronisieren.
    pub menu_sync: &'static str,
    /// Menü: WLAN einrichten.
    pub menu_wifi: &'static str,
    /// Menü: Web-Ansicht.
    pub menu_web: &'static str,
    /// Menü: Einstellungen.
    pub menu_settings: &'static str,
    /// Menü: Info.
    pub menu_info: &'static str,
    /// Aufnahme: Wort vor der Uhrzeit.
    pub since: &'static str,
    /// Aufnahme: REC.
    pub rec: &'static str,
    /// Aufnahme: PAUSE.
    pub pause: &'static str,
    /// Aufnahme, REC: beenden und speichern.
    pub rec_stop: &'static str,
    /// Aufnahme: Zahl der gesetzten Marker, steht hinter der Zahl.
    pub tag_markers: &'static str,
    /// Aufgaben, REC halten: abhaken.
    pub tag_hold_done: &'static str,
    /// Aufnahme, HOCH: Marker setzen.
    pub rec_mark: &'static str,
    /// Aufnahme: Pause.
    pub rec_pause: &'static str,
    /// Aufnahme: fortsetzen.
    pub rec_resume: &'static str,
    /// Meldung gespeichert: Titel.
    pub saved: &'static str,
    /// Meldung gespeichert: Satz.
    pub saved_text: &'static str,
    /// Meldung Fehler: Titel.
    pub error: &'static str,
    /// Fehler: keine Karte.
    pub error_no_card: &'static str,
    /// Fehler: Karte voll.
    pub error_card_full: &'static str,
    /// Fehler: kein WLAN.
    pub error_no_wifi: &'static str,
    /// Fehler: unbekannt.
    pub error_other: &'static str,
    /// Meldung Sync: Titel.
    pub sync: &'static str,
    /// Meldung Sync: Satz.
    pub sync_text: &'static str,
    /// Meldung und Seite WLAN-Einrichtung: Titel.
    pub wifi_setup: &'static str,
    /// Meldung WLAN-Einrichtung: Satz.
    pub wifi_setup_text: &'static str,
    /// Meldung und Seite Web-Ansicht: Titel.
    pub web_view: &'static str,
    /// Meldung Web-Ansicht: Satz, solange der Server startet.
    pub web_view_text: &'static str,
    /// Etikett Adresse.
    pub tag_address: &'static str,
    /// Etikett PIN.
    pub tag_pin: &'static str,
    /// Etikett Netzname.
    pub tag_network: &'static str,
    /// Etikett Passwort.
    pub tag_password: &'static str,
    /// Aufgaben: Liste leer.
    pub no_tasks: &'static str,
    /// Einstellungen: Drehung.
    pub set_rotation: &'static str,
    /// Einstellungen: Einschalter.
    pub set_power: &'static str,
    /// Einstellungen: Ansagen.
    pub set_voice: &'static str,
    /// Einstellungen: Display.
    pub set_display: &'static str,
    /// Einstellungen: Zurück.
    pub set_back: &'static str,
    /// Wert: Taster.
    pub button: &'static str,
    /// Wert: Schieber.
    pub slider: &'static str,
    /// Schalter an.
    pub on: &'static str,
    /// Schalter aus.
    pub off: &'static str,
    /// Info: Firmware.
    pub tag_firmware: &'static str,
    /// Info: freier Speicher.
    pub tag_memory: &'static str,
    /// Info: IP-Adresse.
    pub tag_ip: &'static str,
    /// Info: Host.
    pub tag_host: &'static str,
    /// Info: ohne WLAN.
    pub no_wifi: &'static str,
    /// Info: ohne Kopplung.
    pub no_host: &'static str,
}

/// Deutsche Texte.
pub const DE: Texts = Texts {
    stand: "Stand",
    clock_unset: "Uhr nicht gestellt",
    nothing_planned: "Nichts geplant",
    tag_appointment: "TERMIN",
    tag_task: "AUFGABE",
    tag_next_none: "ALS NÄCHSTES",
    tag_briefing: "BRIEFING",
    no_briefing: "Noch kein Briefing",
    key_briefing: "Briefing",
    key_menu: "Menü",
    key_record: "Aufnahme",
    key_select: "wählen",
    key_open: "öffnen",
    key_toggle: "umschalten",
    key_back: "zurück",
    key_end: "beenden",
    key_to_start: "zum Start",
    page: "Seite",
    menu_tasks: "Aufgaben",
    menu_sync: "Synchronisieren",
    menu_wifi: "WLAN einrichten",
    menu_web: "Web-Ansicht",
    menu_settings: "Einstellungen",
    menu_info: "Info",
    since: "seit",
    rec: "REC",
    pause: "PAUSE",
    rec_stop: "speichern",
    tag_markers: "MARKER",
    tag_hold_done: "LANG: OK",
    rec_mark: "Marker",
    rec_pause: "Pause",
    rec_resume: "fortsetzen",
    saved: "Gesichert",
    saved_text: "Die Aufnahme liegt auf der Karte und geht beim nächsten Sync an den Host.",
    error: "Fehler",
    error_no_card: "Keine microSD-Karte gefunden.",
    error_card_full: "Die microSD-Karte ist voll.",
    error_no_wifi: "Kein WLAN verbunden.",
    error_other: "Unbekannter Fehler, Details im Log.",
    sync: "Sync läuft",
    sync_text: "Wartende Aufnahmen gehen jetzt an den Host.",
    wifi_setup: "WLAN einrichten",
    wifi_setup_text: "Am Handy mit dem WLAN des Geräts verbinden und dort einrichten.",
    web_view: "Web-Ansicht",
    web_view_text: "Verbinde mit dem WLAN, einen Moment.",
    tag_address: "ADRESSE",
    tag_network: "NETZ",
    tag_pin: "PIN",
    tag_password: "PASSWORT",
    no_tasks: "Keine Aufgaben",
    set_rotation: "Drehung",
    set_power: "Einschalter",
    set_voice: "Ansagen",
    set_display: "Display",
    set_back: "Zurück",
    button: "Taster",
    slider: "Schieber",
    on: "an",
    off: "aus",
    tag_firmware: "FIRMWARE",
    tag_memory: "SPEICHER FREI",
    tag_ip: "IP-ADRESSE",
    tag_host: "HOST",
    no_wifi: "kein WLAN",
    no_host: "nicht gekoppelt",
};
