//! Zeichnet die Bildschirme auf ein `DrawTarget` mit `BinaryColor`.
//!
//! Gestaltung für ein langsames Display (Auftrag Display, Teil 2): Jeder
//! Bildschirm zeigt viel auf einmal, nur Schwarz und Weiß, kein Dithering.
//! Hervorhebung nur durch Invertieren und Linien. Listen mit 7 nummerierten
//! Einträgen je Seite. Schriften aus `embedded-graphics` im Zeichensatz
//! ISO-8859-1, damit Umlaute, ß und ° funktionieren.

use core::fmt::Write;

use embedded_graphics::mono_font::iso_8859_1::{
    FONT_6X10, FONT_7X13, FONT_9X15, FONT_9X15_BOLD, FONT_10X20,
};
use embedded_graphics::mono_font::{MonoFont, MonoTextStyle, MonoTextStyleBuilder};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Circle, Line, PrimitiveStyle, Rectangle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};

use super::data::{Controller, Header, NextKind, PowerSwitch, SetupAccess, Time, UiData};
use super::state::{
    ErrorKind, MenuItem, MessageKind, ROWS_PER_PAGE, SETTINGS_ITEMS, Screen, SettingsItem, Ui,
    menu_item, menu_len, settings_item,
};
use super::text::{TextBuf, ellipsize, truncate, wrap};

const WIDTH: i32 = 200;
const HEADER_H: i32 = 16;
const LIST_TOP: i32 = 18;
const ROW_H: i32 = 24;
const FOOTER_TOP: i32 = 187;
const MARGIN: i32 = 4;
const HEADER_PENDING_X: i32 = 82;
const HEADER_RIGHT: i32 = 197;

const INK: BinaryColor = BinaryColor::On;
const PAPER: BinaryColor = BinaryColor::Off;

/// Zeichnet den aktuellen Bildschirm von `ui`.
///
/// # Errors
///
/// Gibt Fehler des `DrawTarget` weiter; der Framebuffer hat keine.
pub fn render<D>(ui: &Ui, data: &UiData<'_>, target: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    render_screen(ui.screen(), data, target)
}

/// Zeichnet `screen`. Für die Vorschau und Tests auch ohne [`Ui`] nutzbar.
///
/// # Errors
///
/// Gibt Fehler des `DrawTarget` weiter.
pub fn render_screen<D>(screen: Screen, data: &UiData<'_>, t: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    t.clear(PAPER)?;
    draw_header(t, &data.header)?;
    match screen {
        Screen::Start => draw_start(t, data),
        Screen::Menu { selected } => draw_menu(t, data, selected),
        Screen::Recording {
            plugin,
            started,
            paused,
        } => draw_recording(t, data, plugin, started, paused),
        Screen::Message(kind) => draw_message(t, kind, data),
        Screen::Tasks { selected } => draw_tasks(t, data, selected),
        Screen::Settings { selected } => draw_settings(t, data, selected),
        Screen::Info => draw_info(t, data),
    }
}

// ---------------------------------------------------------------------------
// Grundbausteine

const fn char_width(font: &MonoFont<'_>) -> i32 {
    (font.character_size.width + font.character_spacing) as i32
}

fn text_width(s: &str, font: &MonoFont<'_>) -> i32 {
    s.chars().count() as i32 * char_width(font)
}

#[allow(clippy::too_many_arguments)]
fn text<D>(
    t: &mut D,
    s: &str,
    x: i32,
    y: i32,
    font: &'static MonoFont<'static>,
    color: BinaryColor,
    alignment: Alignment,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(font, color);
    let layout = TextStyleBuilder::new()
        .baseline(Baseline::Top)
        .alignment(alignment)
        .build();
    Text::with_text_style(s, Point::new(x, y), style, layout).draw(t)?;
    Ok(())
}

fn fill<D>(t: &mut D, x: i32, y: i32, w: u32, h: u32, color: BinaryColor) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    Rectangle::new(Point::new(x, y), Size::new(w, h))
        .into_styled(PrimitiveStyle::with_fill(color))
        .draw(t)
}

fn hline<D>(t: &mut D, y: i32, x0: i32, x1: i32, width: u32) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    Line::new(Point::new(x0, y), Point::new(x1, y))
        .into_styled(PrimitiveStyle::with_stroke(INK, width))
        .draw(t)
}

fn fmt_time(time: Time) -> TextBuf<8> {
    let mut b = TextBuf::new();
    let _ = write!(b, "{:02}:{:02}", time.hour, time.minute);
    b
}

/// Zeichnet umbrochenen Text ab `y`, höchstens `max_lines` Zeilen. Passt
/// nicht alles, endet die letzte Zeile mit „...“. Gibt die nächste freie
/// Zeile zurück.
#[allow(clippy::too_many_arguments)]
fn paragraph<D>(
    t: &mut D,
    s: &str,
    x: i32,
    y: i32,
    font: &'static MonoFont<'static>,
    line_h: i32,
    max_lines: usize,
) -> Result<i32, D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let max_chars = ((WIDTH - x - MARGIN) / char_width(font)).max(4) as usize;
    let mut lines = wrap(s, max_chars).peekable();
    let mut y = y;
    let mut count = 0;
    while let Some(line) = lines.next() {
        count += 1;
        if count == max_lines && lines.peek().is_some() {
            let last = ellipsize::<96>(line, max_chars);
            text(t, last.as_str(), x, y, font, INK, Alignment::Left)?;
            return Ok(y + line_h);
        }
        text(t, line, x, y, font, INK, Alignment::Left)?;
        y += line_h;
        if count == max_lines {
            break;
        }
    }
    Ok(y)
}

// ---------------------------------------------------------------------------
// Kopf- und Fußzeile

fn draw_header<D>(t: &mut D, header: &Header) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    fill(t, 0, 0, WIDTH as u32, HEADER_H as u32, INK)?;

    // Akku: Umriss, Pol, Füllung nach Prozent.
    Rectangle::new(Point::new(3, 4), Size::new(14, 8))
        .into_styled(PrimitiveStyle::with_stroke(PAPER, 1))
        .draw(t)?;
    fill(t, 17, 6, 2, 4, PAPER)?;
    let mut label = TextBuf::<8>::new();
    match header.battery_percent {
        Some(p) => {
            let p = u32::from(p.min(100));
            let w = (p * 10).div_ceil(100);
            if w > 0 {
                fill(t, 5, 6, w, 4, PAPER)?;
            }
            let _ = write!(label, "{p}%");
        }
        None => label.push_str("--"),
    }
    // Feste Spalten mit mindestens 6 px Abstand: Prozent 22..46, WLAN 52..76,
    // Aufnahmen ab 82, „Stand HH:MM“ rechtsbündig bis 197.
    text(t, label.as_str(), 22, 3, &FONT_6X10, PAPER, Alignment::Left)?;

    // WLAN: durchgestrichen, wenn nicht verbunden.
    let wifi_style = if header.wifi {
        MonoTextStyle::new(&FONT_6X10, PAPER)
    } else {
        MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(PAPER)
            .strikethrough()
            .build()
    };
    Text::with_baseline("WLAN", Point::new(52, 3), wifi_style, Baseline::Top).draw(t)?;

    // Wartende Aufnahmen.
    let mut pending_end = 0;
    if header.pending > 0 {
        let mut pending = TextBuf::<16>::new();
        if header.pending > 99 {
            pending.push_str("99+");
        } else {
            let _ = write!(pending, "{}", header.pending);
        }
        pending.push_str(" Aufn.");
        pending_end = HEADER_PENDING_X + text_width(pending.as_str(), &FONT_6X10);
        text(
            t,
            pending.as_str(),
            HEADER_PENDING_X,
            3,
            &FONT_6X10,
            PAPER,
            Alignment::Left,
        )?;
    }

    // Stand der Daten statt laufender Uhr.
    if let Some(stand) = header.stand {
        let mut s = TextBuf::<16>::new();
        let _ = write!(s, "Stand {}", fmt_time(stand).as_str());
        // Wird es eng (viele wartende Aufnahmen), bleibt nur die Uhrzeit.
        if HEADER_RIGHT - text_width(s.as_str(), &FONT_6X10) < pending_end + 6 {
            s = TextBuf::new();
            s.push_str(fmt_time(stand).as_str());
        }
        text(
            t,
            s.as_str(),
            HEADER_RIGHT,
            3,
            &FONT_6X10,
            PAPER,
            Alignment::Right,
        )?;
    }
    Ok(())
}

fn draw_footer<D>(t: &mut D, left: &str, right: &str) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    hline(t, FOOTER_TOP, 0, WIDTH - 1, 1)?;
    text(
        t,
        left,
        MARGIN,
        FOOTER_TOP + 3,
        &FONT_6X10,
        INK,
        Alignment::Left,
    )?;
    text(
        t,
        right,
        WIDTH - MARGIN,
        FOOTER_TOP + 3,
        &FONT_6X10,
        INK,
        Alignment::Right,
    )
}

// ---------------------------------------------------------------------------
// Listen

struct RowText {
    label: TextBuf<64>,
    tag: TextBuf<16>,
    /// Trennlinie über der Zeile (zwischen Plugins und festen Einträgen).
    separator: bool,
}

impl RowText {
    fn new(label: &str) -> Self {
        let mut l = TextBuf::new();
        l.push_str(label);
        Self {
            label: l,
            tag: TextBuf::new(),
            separator: false,
        }
    }

    fn with_tag(mut self, tag: &str) -> Self {
        self.tag.push_str(tag);
        self
    }
}

fn page_text(selected: usize, len: usize) -> TextBuf<16> {
    let pages = len.div_ceil(ROWS_PER_PAGE).max(1);
    let page = (selected / ROWS_PER_PAGE).min(pages - 1) + 1;
    let mut b = TextBuf::new();
    let _ = write!(b, "Seite {page}/{pages}");
    b
}

/// Liste mit Nummern, invertierter Auswahl und Seitenwechsel.
fn draw_list<D>(
    t: &mut D,
    title: &str,
    len: usize,
    selected: usize,
    numbered: bool,
    font: &'static MonoFont<'static>,
    row: &dyn Fn(usize) -> RowText,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let selected = selected.min(len.saturating_sub(1));
    let first = selected / ROWS_PER_PAGE * ROWS_PER_PAGE;
    for slot in 0..ROWS_PER_PAGE {
        let index = first + slot;
        if index >= len {
            break;
        }
        let top = LIST_TOP + slot as i32 * ROW_H;
        let content = row(index);
        let is_selected = index == selected;
        let color = if is_selected {
            fill(t, 0, top, WIDTH as u32, (ROW_H - 1) as u32, INK)?;
            PAPER
        } else {
            INK
        };
        if content.separator && slot > 0 && !is_selected {
            Line::new(
                Point::new(MARGIN, top - 1),
                Point::new(WIDTH - MARGIN, top - 1),
            )
            .into_styled(PrimitiveStyle::with_stroke(INK, 1))
            .draw(t)?;
        }
        let tag_w = if content.tag.as_str().is_empty() {
            0
        } else {
            content.tag.as_str().chars().count() as i32 * char_width(&FONT_6X10) + 6
        };
        let mut label = TextBuf::<80>::new();
        if numbered {
            let _ = write!(label, "{:>2} ", index + 1);
        }
        let max_chars = ((WIDTH - 2 * MARGIN - tag_w) / char_width(font)) as usize;
        let rest = max_chars.saturating_sub(label.as_str().chars().count());
        label.push_str(truncate::<64>(content.label.as_str(), rest).as_str());
        let label_y = top + (ROW_H - font.character_size.height as i32) / 2;
        text(
            t,
            label.as_str(),
            MARGIN,
            label_y,
            font,
            color,
            Alignment::Left,
        )?;
        if tag_w > 0 {
            text(
                t,
                content.tag.as_str(),
                WIDTH - MARGIN,
                top + 7,
                &FONT_6X10,
                color,
                Alignment::Right,
            )?;
        }
    }
    let pages = if len > ROWS_PER_PAGE {
        page_text(selected, len)
    } else {
        TextBuf::new()
    };
    draw_footer(t, title, pages.as_str())
}

// ---------------------------------------------------------------------------
// Bildschirme

fn draw_start<D>(t: &mut D, data: &UiData<'_>) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    // Datum groß.
    match data.today {
        Some(date) => {
            text(
                t,
                date.weekday().name_de(),
                MARGIN,
                20,
                &FONT_10X20,
                INK,
                Alignment::Left,
            )?;
            let mut line = TextBuf::<32>::new();
            let _ = write!(line, "{}. {} {}", date.day, date.month_name_de(), date.year);
            text(
                t,
                line.as_str(),
                MARGIN,
                42,
                &FONT_9X15,
                INK,
                Alignment::Left,
            )?;
        }
        None => {
            text(
                t,
                "Uhr nicht",
                MARGIN,
                20,
                &FONT_10X20,
                INK,
                Alignment::Left,
            )?;
            text(t, "gestellt", MARGIN, 42, &FONT_9X15, INK, Alignment::Left)?;
        }
    }
    hline(t, 62, 0, WIDTH - 1, 1)?;

    // Nächste Aufgabe oder nächster Termin.
    match data.next {
        Some(next) => {
            // Uhrzeit in der Beschriftung, damit ein langes erstes Wort den
            // Text nicht von der Uhrzeit wegbricht.
            let mut label = TextBuf::<40>::new();
            label.push_str(match next.kind {
                NextKind::Task => "Nächste Aufgabe",
                NextKind::Appointment => "Nächster Termin",
            });
            if let Some(time) = next.time {
                let _ = write!(label, ", {} Uhr", fmt_time(time).as_str());
            }
            text(
                t,
                label.as_str(),
                MARGIN,
                66,
                &FONT_6X10,
                INK,
                Alignment::Left,
            )?;
            paragraph(t, next.text, MARGIN, 78, &FONT_9X15_BOLD, 16, 2)?;
        }
        None => {
            text(
                t,
                "Als Nächstes",
                MARGIN,
                66,
                &FONT_6X10,
                INK,
                Alignment::Left,
            )?;
            text(
                t,
                "Nichts geplant",
                MARGIN,
                78,
                &FONT_9X15,
                INK,
                Alignment::Left,
            )?;
        }
    }
    hline(t, 113, 0, WIDTH - 1, 1)?;

    // Kurzfassung des Tagesbriefings.
    text(t, "Briefing", MARGIN, 117, &FONT_6X10, INK, Alignment::Left)?;
    if data.briefing.trim().is_empty() {
        text(
            t,
            "Noch kein Briefing",
            MARGIN,
            130,
            &FONT_7X13,
            INK,
            Alignment::Left,
        )?;
    } else {
        paragraph(t, data.briefing, MARGIN, 130, &FONT_7X13, 14, 5)?;
    }
    Ok(())
}

fn menu_label<'a>(data: &UiData<'a>, item: MenuItem) -> &'a str {
    match item {
        MenuItem::Plugin(i) => data.plugins.get(i).map_or("?", |p| p.name),
        MenuItem::Tasks => "Aufgaben",
        MenuItem::Sync => "Synchronisieren",
        MenuItem::Wifi => "WLAN einrichten",
        MenuItem::Settings => "Einstellungen",
        MenuItem::Info => "Info",
    }
}

fn draw_menu<D>(t: &mut D, data: &UiData<'_>, selected: usize) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let row = |index: usize| {
        let item = menu_item(data, index);
        let mut r = RowText::new(menu_label(data, item));
        match item {
            MenuItem::Plugin(i) if i == data.default_plugin => r = r.with_tag("Std"),
            MenuItem::Tasks => r.separator = true,
            _ => {}
        }
        r
    };
    draw_list(t, "Menü", menu_len(data), selected, true, &FONT_9X15, &row)
}

fn draw_recording<D>(
    t: &mut D,
    data: &UiData<'_>,
    plugin: usize,
    started: Time,
    paused: bool,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    // Symbol: gefüllter Kreis (Aufnahme) oder zwei Balken (Pause).
    if paused {
        fill(t, 16, 28, 12, 40, INK)?;
        fill(t, 36, 28, 12, 40, INK)?;
    } else {
        Circle::new(Point::new(12, 28), 40)
            .into_styled(PrimitiveStyle::with_fill(INK))
            .draw(t)?;
    }
    let word = if paused { "PAUSE" } else { "REC" };
    // Doppelt versetzt gezeichnet, damit die Schrift kräftiger wirkt.
    text(t, word, 64, 38, &FONT_10X20, INK, Alignment::Left)?;
    text(t, word, 65, 38, &FONT_10X20, INK, Alignment::Left)?;

    let name = data.plugins.get(plugin).map_or("?", |p| p.name);
    let next_y = paragraph(t, name, MARGIN, 82, &FONT_9X15_BOLD, 16, 2)?;
    let mut since = TextBuf::<24>::new();
    let _ = write!(since, "seit {} Uhr", fmt_time(started).as_str());
    text(
        t,
        since.as_str(),
        MARGIN,
        next_y + 2,
        &FONT_9X15,
        INK,
        Alignment::Left,
    )?;

    hline(t, 150, 0, WIDTH - 1, 1)?;
    let hints = [
        "REC: beenden und speichern",
        "HOCH: Marker setzen",
        if paused {
            "RUNTER: fortsetzen"
        } else {
            "RUNTER: Pause"
        },
    ];
    for (i, hint) in hints.iter().enumerate() {
        text(
            t,
            hint,
            MARGIN,
            156 + i as i32 * 13,
            &FONT_6X10,
            INK,
            Alignment::Left,
        )?;
    }
    Ok(())
}

fn draw_message<D>(t: &mut D, kind: MessageKind, data: &UiData<'_>) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let stroke = PrimitiveStyle::with_stroke(INK, 5);
    let (title, detail) = match kind {
        MessageKind::Saved => {
            Line::new(Point::new(78, 52), Point::new(94, 68))
                .into_styled(stroke)
                .draw(t)?;
            Line::new(Point::new(94, 68), Point::new(124, 34))
                .into_styled(stroke)
                .draw(t)?;
            (
                "Gespeichert",
                "Die Aufnahme liegt auf der Karte und geht beim nächsten Sync an den Host.",
            )
        }
        MessageKind::Error(error) => {
            Line::new(Point::new(82, 32), Point::new(118, 68))
                .into_styled(stroke)
                .draw(t)?;
            Line::new(Point::new(118, 32), Point::new(82, 68))
                .into_styled(stroke)
                .draw(t)?;
            let detail = match error {
                ErrorKind::NoCard => "Keine microSD-Karte gefunden.",
                ErrorKind::CardFull => "Die microSD-Karte ist voll.",
                ErrorKind::NoWifi => "Kein WLAN verbunden.",
                ErrorKind::Other => "Unbekannter Fehler, Details im Log.",
            };
            ("Fehler", detail)
        }
        MessageKind::SyncStarted => {
            // Zwei Pfeile im Kreis, vereinfacht als Kreis mit Spitze.
            Circle::new(Point::new(80, 30), 40)
                .into_styled(PrimitiveStyle::with_stroke(INK, 4))
                .draw(t)?;
            fill(t, 112, 26, 12, 12, PAPER)?;
            Line::new(Point::new(110, 28), Point::new(122, 36))
                .into_styled(PrimitiveStyle::with_stroke(INK, 4))
                .draw(t)?;
            (
                "Synchronisiere",
                "Wartende Aufnahmen gehen jetzt an den Host.",
            )
        }
        MessageKind::WifiSetup => {
            for (r, y) in [(40u32, 30), (26, 37), (12, 44)] {
                Circle::new(Point::new(100 - r as i32 / 2, y), r)
                    .into_styled(PrimitiveStyle::with_stroke(INK, 3))
                    .draw(t)?;
            }
            fill(t, 70, 56, 60, 20, PAPER)?;
            if let Some(access) = data.info.setup {
                return draw_setup_access(t, access);
            }
            (
                "WLAN-Einrichtung",
                "Am Handy mit dem WLAN des Geräts verbinden und dort einrichten.",
            )
        }
    };
    text(t, title, WIDTH / 2, 84, &FONT_10X20, INK, Alignment::Center)?;
    paragraph(t, detail, MARGIN + 4, 112, &FONT_7X13, 15, 4)?;
    draw_footer(t, "Taste: zum Start", "")
}

/// Zugangsdaten des Einrichtungs-WLANs: Name, Passwort und Adresse der Seite.
fn draw_setup_access<D>(t: &mut D, access: SetupAccess<'_>) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    text(
        t,
        "WLAN-Einrichtung",
        WIDTH / 2,
        84,
        &FONT_9X15,
        INK,
        Alignment::Center,
    )?;
    text(t, "Netz", MARGIN + 4, 104, &FONT_7X13, INK, Alignment::Left)?;
    text(
        t,
        access.ssid,
        MARGIN + 4,
        117,
        &FONT_9X15,
        INK,
        Alignment::Left,
    )?;
    text(
        t,
        "Passwort",
        MARGIN + 4,
        136,
        &FONT_7X13,
        INK,
        Alignment::Left,
    )?;
    text(
        t,
        access.password,
        MARGIN + 4,
        148,
        &FONT_10X20,
        INK,
        Alignment::Left,
    )?;
    text(
        t,
        crate::einrichtung::SETUP_URL,
        MARGIN + 4,
        171,
        &FONT_7X13,
        INK,
        Alignment::Left,
    )?;
    draw_footer(t, "Taste: beenden", "")
}

fn draw_tasks<D>(t: &mut D, data: &UiData<'_>, selected: usize) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    if data.tasks.is_empty() {
        text(
            t,
            "Keine Aufgaben",
            WIDTH / 2,
            90,
            &FONT_9X15,
            INK,
            Alignment::Center,
        )?;
        return draw_footer(t, "Aufgaben", "REC: zurück");
    }
    let row = |index: usize| {
        let task = &data.tasks[index];
        let mut r = RowText::new(task.text);
        if let Some(due) = task.due {
            let _ = write!(r.tag, "{:02}.{:02}.", due.day, due.month);
        }
        r
    };
    // Kleinere Schrift, damit Aufgabentexte nicht zu früh abbrechen.
    draw_list(
        t,
        "Aufgaben",
        data.tasks.len(),
        selected,
        true,
        &FONT_7X13,
        &row,
    )
}

fn draw_settings<D>(t: &mut D, data: &UiData<'_>, selected: usize) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let s = data.settings;
    let row = |index: usize| match settings_item(index) {
        SettingsItem::Rotation => {
            RowText::new("Drehung").with_tag(if s.rotate_180 { "180°" } else { "0°" })
        }
        SettingsItem::PowerSwitch => RowText::new("Einschalter").with_tag(match s.power_switch {
            PowerSwitch::Button => "Taster",
            PowerSwitch::Slider => "Schieber",
        }),
        SettingsItem::Announcements => {
            RowText::new("Ansagen").with_tag(if s.announcements { "an" } else { "aus" })
        }
        SettingsItem::Controller => RowText::new("Display").with_tag(match s.controller {
            Controller::Jd79660 => "JD79660",
            Controller::Ssd2681 => "SSD2681",
            Controller::Ssd1681 => "SSD1681 S/W",
        }),
        SettingsItem::Back => {
            let mut r = RowText::new("Zurück");
            r.separator = true;
            r
        }
    };
    draw_list(
        t,
        "Einstellungen",
        SETTINGS_ITEMS,
        selected,
        false,
        &FONT_9X15,
        &row,
    )
}

fn draw_info<D>(t: &mut D, data: &UiData<'_>) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let info = data.info;
    let mut heap = TextBuf::<24>::new();
    let _ = write!(heap, "{} KB", info.free_heap_kb);
    let rows: [(&str, &str); 4] = [
        ("Firmware", info.firmware),
        ("Speicher frei", heap.as_str()),
        ("IP-Adresse", info.ip.unwrap_or("kein WLAN")),
        ("Host", info.host.unwrap_or("nicht gekoppelt")),
    ];
    let max_chars = ((WIDTH - 2 * MARGIN) / char_width(&FONT_9X15)) as usize;
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 22 + i as i32 * 40;
        text(t, label, MARGIN, y, &FONT_6X10, INK, Alignment::Left)?;
        let value = truncate::<64>(value, max_chars);
        text(
            t,
            value.as_str(),
            MARGIN,
            y + 12,
            &FONT_9X15,
            INK,
            Alignment::Left,
        )?;
    }
    draw_footer(t, "Info", "Taste: zurück")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::data::{Date, Info, NextItem, Plugin, Settings, Task};
    use crate::ui::framebuffer::Framebuffer;

    fn sample<'a>(plugins: &'a [Plugin<'a>], tasks: &'a [Task<'a>]) -> UiData<'a> {
        UiData {
            header: Header {
                battery_percent: Some(76),
                wifi: false,
                pending: 3,
                stand: Some(Time::new(7, 5)),
            },
            today: Some(Date::new(2026, 12, 12)),
            next: Some(NextItem {
                kind: NextKind::Appointment,
                time: Some(Time::new(14, 30)),
                text: "Zahnarzt",
            }),
            briefing: "Drei Termine, zwei Aufgaben.",
            plugins,
            default_plugin: 0,
            tasks,
            settings: Settings {
                rotate_180: false,
                power_switch: PowerSwitch::Button,
                announcements: false,
                controller: Controller::Jd79660,
            },
            info: Info {
                firmware: "0.1.0",
                free_heap_kb: 312,
                ip: None,
                host: None,
                setup: None,
            },
        }
    }

    #[test]
    fn wifi_setup_screen_shows_the_access_data() {
        let plugins = [Plugin { name: "Auto" }];
        let tasks = [];
        let mut data = sample(&plugins, &tasks);
        let screen = Screen::Message(MessageKind::WifiSetup);
        let mut without = Framebuffer::new(false);
        render_screen(screen, &data, &mut without).unwrap();
        data.info.setup = Some(SetupAccess {
            ssid: "Cerebro-A1B2",
            password: "k3mrx9q2ab",
        });
        let mut with = Framebuffer::new(false);
        render_screen(screen, &data, &mut with).unwrap();
        assert_ne!(without.as_bytes(), with.as_bytes());
    }

    #[test]
    fn every_screen_draws_and_has_ink() {
        let plugins = [Plugin { name: "Auto" }];
        let tasks = [Task {
            text: "Milch",
            due: None,
        }];
        let data = sample(&plugins, &tasks);
        let screens = [
            Screen::Start,
            Screen::Menu { selected: 2 },
            Screen::Recording {
                plugin: 0,
                started: Time::new(9, 0),
                paused: false,
            },
            Screen::Message(MessageKind::Saved),
            Screen::Tasks { selected: 0 },
            Screen::Settings { selected: 1 },
            Screen::Info,
        ];
        for screen in screens {
            let mut fb = Framebuffer::new(false);
            render_screen(screen, &data, &mut fb).unwrap();
            let black: u32 = fb.as_bytes().iter().map(|b| b.count_ones()).sum();
            // Kopfzeile allein ist schon 200 × 16 schwarz (abzüglich Schrift).
            assert!(black > 2_000, "{screen:?}: {black}");
        }
    }

    #[test]
    fn rotated_render_is_point_mirrored() {
        let plugins = [Plugin { name: "Auto" }];
        let data = sample(&plugins, &[]);
        let mut a = Framebuffer::new(false);
        let mut b = Framebuffer::new(true);
        render_screen(Screen::Start, &data, &mut a).unwrap();
        render_screen(Screen::Start, &data, &mut b).unwrap();
        for (x, y) in [(0, 0), (5, 8), (100, 30), (199, 199)] {
            assert_eq!(a.is_black(x, y), b.is_black(199 - x, 199 - y));
        }
    }

    #[test]
    fn menu_pages_show_page_number() {
        assert_eq!(page_text(0, 12).as_str(), "Seite 1/2");
        assert_eq!(page_text(7, 12).as_str(), "Seite 2/2");
        assert_eq!(page_text(0, 0).as_str(), "Seite 1/1");
    }
}
