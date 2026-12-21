//! Daten, die die Firmware für die Anzeige bereitstellt.
//!
//! Alles ist geliehen (`&str`, Slices), damit der Core ohne `alloc` auskommt.
//! Die Firmware hält die Daten (aus Manifest, Host-Sync, Einstellungen) und
//! gibt bei jedem Ereignis und jedem Zeichnen eine Sicht darauf mit.

/// Uhrzeit, Stunden und Minuten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    /// 0 bis 23.
    pub hour: u8,
    /// 0 bis 59.
    pub minute: u8,
}

impl Time {
    /// Uhrzeit aus Stunde und Minute.
    #[must_use]
    pub const fn new(hour: u8, minute: u8) -> Self {
        Self { hour, minute }
    }
}

/// Kalenderdatum (gregorianisch).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    /// Jahr, zum Beispiel 2026.
    pub year: u16,
    /// 1 bis 12.
    pub month: u8,
    /// 1 bis 31.
    pub day: u8,
}

/// Wochentag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weekday {
    /// Montag.
    Monday,
    /// Dienstag.
    Tuesday,
    /// Mittwoch.
    Wednesday,
    /// Donnerstag.
    Thursday,
    /// Freitag.
    Friday,
    /// Samstag.
    Saturday,
    /// Sonntag.
    Sunday,
}

impl Weekday {
    /// Deutscher Name.
    #[must_use]
    pub const fn name_de(self) -> &'static str {
        match self {
            Self::Monday => "Montag",
            Self::Tuesday => "Dienstag",
            Self::Wednesday => "Mittwoch",
            Self::Thursday => "Donnerstag",
            Self::Friday => "Freitag",
            Self::Saturday => "Samstag",
            Self::Sunday => "Sonntag",
        }
    }
}

impl Date {
    /// Datum aus Jahr, Monat und Tag.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Wochentag nach dem Verfahren von Sakamoto.
    #[must_use]
    pub fn weekday(self) -> Weekday {
        const OFFSETS: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let month = usize::from(self.month.clamp(1, 12));
        let mut year = u32::from(self.year);
        if month < 3 {
            year = year.saturating_sub(1);
        }
        let day = u32::from(self.day);
        // 0 = Sonntag.
        match (year + year / 4 - year / 100 + year / 400 + OFFSETS[month - 1] + day) % 7 {
            0 => Weekday::Sunday,
            1 => Weekday::Monday,
            2 => Weekday::Tuesday,
            3 => Weekday::Wednesday,
            4 => Weekday::Thursday,
            5 => Weekday::Friday,
            _ => Weekday::Saturday,
        }
    }

    /// Deutscher Monatsname.
    #[must_use]
    pub const fn month_name_de(self) -> &'static str {
        match self.month {
            1 => "Januar",
            2 => "Februar",
            3 => "März",
            4 => "April",
            5 => "Mai",
            6 => "Juni",
            7 => "Juli",
            8 => "August",
            9 => "September",
            10 => "Oktober",
            11 => "November",
            _ => "Dezember",
        }
    }
}

/// Inhalt der Kopfzeile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// Akkustand in Prozent, `None` ohne Messung.
    pub battery_percent: Option<u8>,
    /// WLAN verbunden.
    pub wifi: bool,
    /// Anzahl wartender Aufnahmen (noch nicht beim Host).
    pub pending: u16,
    /// Stand der Daten, angezeigt als „Stand HH:MM“ statt laufender Uhr.
    pub stand: Option<Time>,
}

/// Plugin aus dem Manifest (Spezifikation 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plugin<'a> {
    /// Anzeigename.
    pub name: &'a str,
}

/// Art des nächsten Eintrags auf dem Startbildschirm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextKind {
    /// Aufgabe.
    Task,
    /// Termin.
    Appointment,
}

/// Nächste Aufgabe oder nächster Termin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NextItem<'a> {
    /// Aufgabe oder Termin.
    pub kind: NextKind,
    /// Uhrzeit, falls bekannt.
    pub time: Option<Time>,
    /// Text.
    pub text: &'a str,
}

/// Aufgabe aus der Liste vom Host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Task<'a> {
    /// Text der Aufgabe.
    pub text: &'a str,
    /// Fälligkeit, falls gesetzt.
    pub due: Option<Date>,
}

/// Einschaltlogik (Spezifikation 4, Punkt 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerSwitch {
    /// PWR ist ein Taster (unmodifiziertes Board).
    Button,
    /// PWR ist der rastende Schieber (Rev H).
    Slider,
}

/// Display-Controller, per Einstellung gewählt, nicht automatisch erkannt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controller {
    /// SSD2681, Panel GDEM0154F61H. Verbaut: Aufdruck „F61H“ auf dem Panel,
    /// bestätigt von Traum am 12.12.2026.
    Ssd2681,
    /// JD79660, Panel GDEM0154F51H, laut Waveshare-Datenblatt des Boards.
    Jd79660,
    /// SSD1681-Familie, Schwarz/Weiß-Panel des Waveshare ESP32-S3-ePaper-1.54
    /// (Befehlssatz laut Datenblatt, Controllername nicht von Waveshare bestätigt).
    Ssd1681,
}

/// Einstellungen, die die Oberfläche anzeigt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Drehung der Anzeige.
    pub rotation: super::framebuffer::Rotation,
    /// Einschaltlogik.
    pub power_switch: PowerSwitch,
    /// Gesprochene Ansagen im Menü (Standard aus).
    pub announcements: bool,
    /// Display-Controller.
    pub controller: Controller,
}

/// Inhalt des Info-Bildschirms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Info<'a> {
    /// Firmware-Version.
    pub firmware: &'a str,
    /// Freier Heap in KB.
    pub free_heap_kb: u32,
    /// Eigene IP-Adresse, `None` ohne WLAN.
    pub ip: Option<&'a str>,
    /// Host-Adresse, `None` ohne Kopplung.
    pub host: Option<&'a str>,
    /// Zugang zum Einrichtungs-WLAN, `None`, solange es nicht läuft.
    pub setup: Option<SetupAccess<'a>>,
    /// Zugang zur Web-Ansicht, `None`, solange der Server nicht läuft.
    pub web: Option<WebAccess<'a>>,
}

/// Zugang zum WLAN des Geräts für die Einrichtungsseite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetupAccess<'a> {
    /// Netzname.
    pub ssid: &'a str,
    /// Passwort (WPA2).
    pub password: &'a str,
}

/// Zugang zur Web-Ansicht im Heimnetz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebAccess<'a> {
    /// Adresse im Heimnetz, etwa `cerebro.local`.
    pub host: &'a str,
    /// IP-Adresse im Heimnetz.
    pub ip: &'a str,
    /// PIN (sechs Ziffern).
    pub pin: &'a str,
}

/// Alles, was die Oberfläche zum Entscheiden und Zeichnen braucht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiData<'a> {
    /// Kopfzeile.
    pub header: Header,
    /// Heutiges Datum, `None` ohne gestellte Uhr.
    pub today: Option<Date>,
    /// Nächste Aufgabe oder nächster Termin.
    pub next: Option<NextItem<'a>>,
    /// Kurzfassung des Tagesbriefings, leer, wenn keine vorliegt.
    pub briefing: &'a str,
    /// Plugins aus dem Manifest, in Menü-Reihenfolge.
    pub plugins: &'a [Plugin<'a>],
    /// Index des Standard-Plugins in `plugins`.
    pub default_plugin: usize,
    /// Aufgaben vom Host.
    pub tasks: &'a [Task<'a>],
    /// Einstellungen.
    pub settings: Settings,
    /// Info-Bildschirm.
    pub info: Info<'a>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekday_of_known_dates() {
        assert_eq!(Date::new(2026, 12, 12).weekday(), Weekday::Saturday);
        assert_eq!(Date::new(2026, 1, 1).weekday(), Weekday::Thursday);
        assert_eq!(Date::new(2000, 2, 29).weekday(), Weekday::Tuesday);
        assert_eq!(Date::new(2024, 3, 1).weekday(), Weekday::Friday);
    }

    #[test]
    fn month_names() {
        assert_eq!(Date::new(2026, 3, 1).month_name_de(), "März");
        assert_eq!(Date::new(2026, 12, 1).month_name_de(), "Dezember");
    }
}
