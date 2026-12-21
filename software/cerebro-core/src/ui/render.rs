//! Zeichnet die Bildschirme auf ein `DrawTarget` mit `BinaryColor`.
//!
//! Gestaltung „Etikett auf Perforation“ (Entwurf 1, Maßblatt vom 20.12.2026):
//! 200 × 200 Pixel, nur Schwarz und Weiß, kein Dithering, Raster 4 px. Jeder
//! Bildschirm ist ein Zettel mit Perforationslinien oben und unten, Etiketten
//! für Gruppen und Tastensymbolen in der Fußzeile. Alle Formen sind
//! Rechtecke, Linien und Rasterkreise wie im Referenzrenderer des Entwurfs,
//! damit das Ergebnis pixelgenau übereinstimmt. Schriften: [`super::fonts`],
//! Texte: [`super::strings`].

use core::fmt::Write;

use embedded_graphics::mono_font::{MonoFont, MonoTextStyle};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyle, Rectangle};
use embedded_graphics::text::{Baseline, Text};

use super::data::{
    Controller, Header, NextKind, PowerSwitch, SetupAccess, Time, UiData, WebAccess,
};
use super::fonts::{F6, F7, F8, F12, F16};
use super::state::{
    ErrorKind, MenuItem, MessageKind, ROWS_PER_PAGE, SETTINGS_ITEMS, Screen, SettingsItem, Ui,
    menu_item, menu_len, settings_item,
};
use super::strings::{DE, Texts};
use super::text::{TextBuf, ellipsize, truncate, wrap};

const INK: BinaryColor = BinaryColor::On;
const PAPER: BinaryColor = BinaryColor::Off;

/// Rechter Rand des Inhalts (Maßblatt: Inhalt x 4 bis 195, rechtsbündig bis 196).
const RIGHT: i32 = 196;
/// Obere Perforation (y 14 und 15) und untere (y 185 und 186).
const PERFORATION_TOP: i32 = 14;
const PERFORATION_BOTTOM: i32 = 185;
/// Oberkante der Fußzeile.
const FOOTER_Y: i32 = 188;

type Res<D> = Result<(), <D as DrawTarget>::Error>;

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
    let mut p = Pen { t };
    let x = &DE;
    draw_header(&mut p, x, &data.header)?;
    match screen {
        Screen::Start => draw_start(&mut p, x, data),
        Screen::Menu { selected } => draw_menu(&mut p, x, data, selected),
        Screen::Recording {
            plugin,
            started,
            paused,
        } => draw_recording(&mut p, x, data, plugin, started, paused),
        Screen::Message(kind) => draw_message(&mut p, x, kind, data),
        Screen::Tasks { selected } => draw_tasks(&mut p, x, data, selected),
        Screen::Settings { selected } => draw_settings(&mut p, x, data, selected),
        Screen::Info => draw_info(&mut p, x, data),
    }
}

// ---------------------------------------------------------------------------
// Grundbausteine

/// Zeichenstift mit den Rastergrundformen des Entwurfs.
struct Pen<'a, D: DrawTarget<Color = BinaryColor>> {
    t: &'a mut D,
}

fn chars(s: &str) -> i32 {
    s.chars().count() as i32
}

/// Breite von `s` in Pixel (Monospace).
fn width_of(s: &str, font: &MonoFont<'_>) -> i32 {
    chars(s) * font.character_size.width as i32
}

impl<D: DrawTarget<Color = BinaryColor>> Pen<'_, D> {
    /// Gefülltes Rechteck.
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: BinaryColor) -> Res<D> {
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32))
            .into_styled(PrimitiveStyle::with_fill(c))
            .draw(self.t)
    }

    /// Rahmen der Dicke `t` innen am Rechteck.
    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, c: BinaryColor) -> Res<D> {
        self.rect(x, y, w, t, c)?;
        self.rect(x, y + h - t, w, t, c)?;
        self.rect(x, y, t, h, c)?;
        self.rect(x + w - t, y, t, h, c)
    }

    /// Waagrechte Linie der Dicke `t`.
    fn hline(&mut self, x: i32, y: i32, w: i32, t: i32, c: BinaryColor) -> Res<D> {
        self.rect(x, y, w, t, c)
    }

    /// Gestrichelte Linie: `on` an, `off` aus, Dicke `t`.
    fn dash(&mut self, x: i32, y: i32, w: i32, t: i32, on: i32, off: i32) -> Res<D> {
        let mut i = 0;
        while i < w {
            self.rect(x + i, y, on.min(w - i), t, INK)?;
            i += on + off;
        }
        Ok(())
    }

    /// Rechteck, dessen Ecken stufenweise (Radius `r`) in der Gegenfarbe stehen.
    fn round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: BinaryColor) -> Res<D> {
        self.rect(x, y, w, h, c)?;
        let o = c.invert();
        for i in 0..r {
            let n = r - i;
            self.rect(x, y + i, n, 1, o)?;
            self.rect(x + w - n, y + i, n, 1, o)?;
            self.rect(x, y + h - 1 - i, n, 1, o)?;
            self.rect(x + w - n, y + h - 1 - i, n, 1, o)?;
        }
        Ok(())
    }

    /// Rasterpunkte um `(cx, cy)` mit Abstand-Quadrat in `inner < d <= outer`.
    fn radial(
        &mut self,
        cx: i32,
        cy: i32,
        r: i32,
        inner: i32,
        outer: i32,
        c: BinaryColor,
    ) -> Res<D> {
        let pixels = (-r..=r).flat_map(move |y| {
            (-r..=r).filter_map(move |x| {
                let d = x * x + y * y;
                (inner < d && d <= outer).then_some(Pixel(Point::new(cx + x, cy + y), c))
            })
        });
        self.t.draw_iter(pixels)
    }

    /// Rasterkreis, gefüllt. Schwelle `r² + 0,6·r` wie im Entwurf.
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: BinaryColor) -> Res<D> {
        self.radial(cx, cy, r, -1, r * r + r * 3 / 5, c)
    }

    /// Rasterring mit Außenradius `r` und Dicke `t`.
    fn ring(&mut self, cx: i32, cy: i32, r: i32, t: i32, c: BinaryColor) -> Res<D> {
        let a = r - t;
        self.radial(cx, cy, r, a * a + a * 3 / 5, r * r + r * 3 / 5, c)
    }

    /// Bitmap aus Text: `#` ist Tinte.
    fn bitmap(&mut self, x: i32, y: i32, rows: &[&str]) -> Res<D> {
        let pixels = rows.iter().enumerate().flat_map(|(j, row)| {
            row.chars().enumerate().filter_map(move |(i, ch)| {
                (ch == '#').then_some(Pixel(Point::new(x + i as i32, y + j as i32), INK))
            })
        });
        self.t.draw_iter(pixels)
    }

    /// Text, `y` ist die Oberkante der Zeichenzelle. `bold` druckt mit 1 px Versatz doppelt.
    fn text(
        &mut self,
        x: i32,
        y: i32,
        s: &str,
        font: &'static MonoFont<'static>,
        c: BinaryColor,
        bold: bool,
    ) -> Res<D> {
        let style = MonoTextStyle::new(font, c);
        Text::with_baseline(s, Point::new(x, y), style, Baseline::Top).draw(self.t)?;
        if bold {
            Text::with_baseline(s, Point::new(x + 1, y), style, Baseline::Top).draw(self.t)?;
        }
        Ok(())
    }

    /// Text, linksbündig in Tinte; gibt die Breite zurück.
    fn ink(
        &mut self,
        x: i32,
        y: i32,
        s: &str,
        font: &'static MonoFont<'static>,
    ) -> Result<i32, D::Error> {
        self.text(x, y, s, font, INK, false)?;
        Ok(width_of(s, font))
    }

    /// Text rechtsbündig bis `xr`.
    fn text_right(
        &mut self,
        xr: i32,
        y: i32,
        s: &str,
        font: &'static MonoFont<'static>,
        c: BinaryColor,
    ) -> Res<D> {
        self.text(xr - width_of(s, font), y, s, font, c, false)
    }

    /// Text mittig um `xc`.
    fn text_center(
        &mut self,
        xc: i32,
        y: i32,
        s: &str,
        font: &'static MonoFont<'static>,
    ) -> Res<D> {
        self.text(xc - width_of(s, font) / 2, y, s, font, INK, false)
    }

    /// Invertiertes Etikett (F6, innen 3 px), dahinter eine fein gepunktete Linie bis x 196.
    fn legend_tag(&mut self, x: i32, y: i32, s: &str) -> Res<D> {
        let w = width_of(s, &F6) + 6;
        self.rect(x, y, w, F6.character_size.height as i32 + 2, INK)?;
        self.text(x + 3, y + 1, s, &F6, PAPER, false)?;
        let start = x + w + 3;
        self.dash(start, y + 5, RIGHT - start, 2, 2, 2)
    }

    /// Perforationslinie mit Stanzkerben an beiden Rändern.
    fn perforation(&mut self, y: i32) -> Res<D> {
        self.dash(8, y, 184, 2, 4, 4)?;
        self.ring(0, y + 1, 5, 1, INK)?;
        self.ring(199, y + 1, 5, 1, INK)
    }

    /// Tastensymbol, Höhe 11; gibt die Breite zurück.
    fn key(&mut self, x: i32, y: i32, key: Key) -> Result<i32, D::Error> {
        let w = if key == Key::Rec { 17 } else { 11 };
        self.round_rect(x, y, w, 11, 2, INK)?;
        self.round_rect(x + 1, y + 1, w - 2, 9, 1, PAPER)?;
        let cx = x + w / 2;
        match key {
            Key::Up => {
                for i in 0..4 {
                    self.hline(cx - i, y + 3 + i, 2 * i + 1, 1, INK)?;
                }
            }
            Key::Down => {
                for i in 0..4 {
                    self.hline(cx - (3 - i), y + 3 + i, 2 * (3 - i) + 1, 1, INK)?;
                }
            }
            Key::Rec => self.disc(cx, y + 5, 3, INK)?,
        }
        Ok(w)
    }

    /// Umbrochener Text, höchstens `max_lines` Zeilen zu je `n` Zeichen. Passt nicht
    /// alles, endet die letzte Zeile mit „…“. Gibt die Zahl der Zeilen zurück.
    #[allow(clippy::too_many_arguments)]
    fn paragraph(
        &mut self,
        s: &str,
        x: i32,
        y: i32,
        font: &'static MonoFont<'static>,
        n: usize,
        line_h: i32,
        max_lines: usize,
        centered: bool,
    ) -> Result<i32, D::Error> {
        let mut lines = wrap(s, n).peekable();
        let mut count = 0;
        while let Some(line) = lines.next() {
            let yy = y + count * line_h;
            count += 1;
            let last = count as usize == max_lines && lines.peek().is_some();
            let shown = if last {
                ellipsize::<96>(line, n)
            } else {
                truncate::<96>(line, n)
            };
            if centered {
                self.text_center(x, yy, shown.as_str(), font)?;
            } else {
                self.text(x, yy, shown.as_str(), font, INK, false)?;
            }
            if count as usize == max_lines {
                break;
            }
        }
        Ok(count)
    }
}

/// Gerätetaste als Symbol.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    Up,
    Down,
    Rec,
}

fn fmt_time(time: Time) -> TextBuf<8> {
    let mut b = TextBuf::new();
    let _ = write!(b, "{:02}:{:02}", time.hour, time.minute);
    b
}

// ---------------------------------------------------------------------------
// Kopf- und Fußzeile

/// Mikrofon-Symbol 7 × 8 für wartende Aufnahmen.
const MIC: [&str; 8] = [
    "..###..", "..###..", "..###..", "#.###.#", "#.###.#", ".#####.", "...#...", "..###..",
];

fn draw_header<D>(p: &mut Pen<'_, D>, x: &Texts, header: &Header) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    // Akku: Rahmen 15 × 8, Nippel, Füllung innen 11 px breit nach Prozent.
    p.frame(4, 3, 15, 8, 1, INK)?;
    p.rect(19, 5, 2, 4, INK)?;
    let mut label = TextBuf::<8>::new();
    match header.battery_percent {
        Some(pct) => {
            let pct = i32::from(pct.min(100));
            p.rect(6, 5, (pct * 11 + 50) / 100, 4, INK)?;
            let _ = write!(label, "{pct}%");
        }
        None => label.push_str("--"),
    }
    p.ink(24, 3, label.as_str(), &F6)?;

    // WLAN: vier Balken (ohne Verbindung nur Umriss) und das Wort, durchgestrichen
    // ohne Verbindung.
    for (i, h) in [2, 4, 6, 8].into_iter().enumerate() {
        let bx = 54 + i as i32 * 3;
        if header.wifi {
            p.rect(bx, 3 + 8 - h, 2, h, INK)?;
        } else {
            p.frame(bx, 3 + 8 - h, 2, h, 1, INK)?;
        }
    }
    p.ink(68, 3, x.wlan, &F6)?;
    if !header.wifi {
        p.hline(66, 7, 26, 1, INK)?;
    }

    // Wartende Aufnahmen: Mikrofon und Zahl.
    if header.pending > 0 {
        p.bitmap(100, 3, &MIC)?;
        let mut n = TextBuf::<8>::new();
        if header.pending > 99 {
            n.push_str("99+");
        } else {
            let _ = write!(n, "{}", header.pending);
        }
        p.ink(110, 3, n.as_str(), &F6)?;
    }

    // Stand der Daten statt laufender Uhr.
    if let Some(stand) = header.stand {
        let mut s = TextBuf::<24>::new();
        let _ = write!(s, "{} {}", x.stand, fmt_time(stand).as_str());
        p.text_right(RIGHT, 3, s.as_str(), &F6, INK)?;
    }
    p.perforation(PERFORATION_TOP)
}

/// Fußzeile: Tastensymbole mit Wirkung als Wort, optional rechts ein Text.
fn draw_footer<D>(p: &mut Pen<'_, D>, items: &[(&[Key], &str)], right: Option<&str>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.perforation(PERFORATION_BOTTOM)?;
    let mut x = 4;
    for (keys, label) in items {
        for &k in *keys {
            x += p.key(x, FOOTER_Y, k)? + 2;
        }
        x += 2;
        x += p.ink(x, FOOTER_Y, label, &F6)? + 8;
    }
    if let Some(right) = right {
        p.text_right(RIGHT, FOOTER_Y, right, &F6, INK)?;
    }
    Ok(())
}

fn page_text(x: &Texts, selected: usize, len: usize) -> TextBuf<24> {
    let pages = len.div_ceil(ROWS_PER_PAGE).max(1);
    let page = (selected / ROWS_PER_PAGE).min(pages - 1) + 1;
    let mut b = TextBuf::new();
    let _ = write!(b, "{} {page}/{pages}", x.page);
    b
}

// ---------------------------------------------------------------------------
// Listen

/// Auswahlbalken: x 2 bis 197, Ecken mit Radius 3 gerundet.
fn select_bar<D>(p: &mut Pen<'_, D>, y: i32, h: i32) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.round_rect(2, y, 196, h, 3, INK)
}

/// Farbe des Inhalts: invertiert auf dem Auswahlbalken.
const fn fg(selected: bool) -> BinaryColor {
    if selected { PAPER } else { INK }
}

/// Kasten mit Text in F6 (Std-Markierung, Fälligkeit): Rahmen, bei Auswahl invertiert.
#[allow(clippy::too_many_arguments)]
fn boxed_text<D>(
    p: &mut Pen<'_, D>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    s: &str,
    pad: i32,
    selected: bool,
) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    if selected {
        p.rect(x, y, w, h, PAPER)?;
    } else {
        p.frame(x, y, w, h, 1, INK)?;
    }
    p.text(x + pad, y + 1, s, &F6, INK, false)
}

// ---------------------------------------------------------------------------
// Bildschirme

fn draw_start<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    // Kalenderblatt mit zwei Ringlöchern.
    p.rect(4, 20, 40, 28, INK)?;
    p.rect(11, 21, 3, 3, PAPER)?;
    p.rect(34, 21, 3, 3, PAPER)?;
    match data.today {
        Some(date) => {
            let mut day = TextBuf::<4>::new();
            let _ = write!(day, "{}", date.day);
            p.text(
                24 - chars(day.as_str()) * 6,
                24,
                day.as_str(),
                &F12,
                PAPER,
                false,
            )?;
            p.ink(52, 20, date.weekday().name_de(), &F8)?;
            let mut line = TextBuf::<32>::new();
            let _ = write!(line, "{} {}", date.month_name_de(), date.year);
            p.ink(52, 36, line.as_str(), &F7)?;
        }
        None => {
            p.text(12, 24, "--", &F12, PAPER, false)?;
            p.ink(52, 20, x.clock_unset, &F8)?;
        }
    }

    // Nächster Termin oder nächste Aufgabe.
    match data.next {
        Some(next) => {
            let mut label = TextBuf::<40>::new();
            label.push_str(match next.kind {
                NextKind::Task => x.tag_task,
                NextKind::Appointment => x.tag_appointment,
            });
            if let Some(time) = next.time {
                let _ = write!(label, " · {} {}", fmt_time(time).as_str(), x.clock_suffix);
            }
            p.legend_tag(4, 53, label.as_str().trim_end())?;
            p.paragraph(next.text, 4, 67, &F8, 24, 16, 2, false)?;
        }
        None => {
            p.legend_tag(4, 53, x.tag_next_none)?;
            p.ink(4, 67, x.nothing_planned, &F8)?;
        }
    }

    // Kurzfassung des Tagesbriefings.
    p.legend_tag(4, 104, x.tag_briefing)?;
    if data.briefing.trim().is_empty() {
        p.ink(4, 118, x.no_briefing, &F7)?;
    } else {
        p.paragraph(data.briefing, 4, 118, &F7, 27, 13, 5, false)?;
    }
    draw_footer(
        p,
        &[
            (&[Key::Up], x.key_briefing),
            (&[Key::Down], x.key_menu),
            (&[Key::Rec], x.key_record),
        ],
        None,
    )
}

fn menu_label<'a>(x: &'a Texts, data: &UiData<'a>, item: MenuItem) -> &'a str {
    match item {
        MenuItem::Plugin(i) => data.plugins.get(i).map_or("?", |p| p.name),
        MenuItem::Tasks => x.menu_tasks,
        MenuItem::Sync => x.menu_sync,
        MenuItem::Wifi => x.menu_wifi,
        MenuItem::Web => x.menu_web,
        MenuItem::Settings => x.menu_settings,
        MenuItem::Info => x.menu_info,
    }
}

/// Anfang der Seite, auf der `selected` liegt.
fn page_start(selected: usize, len: usize) -> usize {
    selected.min(len.saturating_sub(1)) / ROWS_PER_PAGE * ROWS_PER_PAGE
}

fn draw_menu<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>, selected: usize) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let len = menu_len(data);
    let selected = selected.min(len.saturating_sub(1));
    let first = page_start(selected, len);
    for (slot, index) in (first..len.min(first + ROWS_PER_PAGE)).enumerate() {
        let y = 19 + slot as i32 * 23;
        let sel = index == selected;
        let item = menu_item(data, index);
        if sel {
            select_bar(p, y, 21)?;
        }
        // Nummer als Tastenkappe, bei Auswahl invertiert.
        let mut num = TextBuf::<8>::new();
        let _ = write!(num, "{}", index + 1);
        let nx = 7 + (21 - 7 * chars(num.as_str())) / 2;
        if sel {
            p.rect(7, y + 3, 21, 15, PAPER)?;
        } else {
            p.frame(7, y + 3, 21, 15, 1, INK)?;
        }
        p.text(nx, y + 4, num.as_str(), &F7, INK, false)?;
        let is_default = matches!(item, MenuItem::Plugin(i) if i == data.default_plugin);
        let max_chars = if is_default { 16 } else { 20 };
        let label = truncate::<96>(menu_label(x, data, item), max_chars);
        p.text(35, y + 3, label.as_str(), &F8, fg(sel), false)?;
        if is_default {
            boxed_text(p, 172, y + 4, 24, 13, x.default_mark, 3, sel)?;
        }
    }
    let page = page_text(x, selected, len);
    draw_footer(
        p,
        &[
            (&[Key::Up, Key::Down], x.key_select),
            (&[Key::Rec], x.key_open),
        ],
        Some(page.as_str()),
    )
}

fn draw_recording<D>(
    p: &mut Pen<'_, D>,
    x: &Texts,
    data: &UiData<'_>,
    plugin: usize,
    started: Time,
    paused: bool,
) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    // Banner: REC schwarz mit Punkt und Tonwellen, PAUSE nur Umriss mit Balken.
    p.rect(4, 20, 192, 36, INK)?;
    if paused {
        p.rect(6, 22, 188, 32, PAPER)?;
        p.rect(16, 28, 6, 20, INK)?;
        p.rect(27, 28, 6, 20, INK)?;
        p.text(54, 22, x.pause, &F16, INK, true)?;
        for i in 0..7 {
            p.rect(144 + i * 7, 37, 4, 2, INK)?;
        }
    } else {
        p.disc(26, 38, 9, PAPER)?;
        p.ring(26, 38, 15, 2, PAPER)?;
        p.text(54, 22, x.rec, &F16, PAPER, true)?;
        for (i, h) in [8, 16, 24, 12, 20, 6, 14, 22, 10].into_iter().enumerate() {
            p.rect(128 + i as i32 * 7, 38 - h / 2, 4, h, PAPER)?;
        }
    }

    let name = data.plugins.get(plugin).map_or("?", |pl| pl.name);
    let lines = p.paragraph(name, 4, 62, &F12, 16, 24, 2, false)?;
    let mut since = TextBuf::<40>::new();
    let _ = write!(
        since,
        "{} {} {}",
        x.since,
        fmt_time(started).as_str(),
        x.since_suffix
    );
    p.ink(4, 62 + 24 * lines + 6, since.as_str().trim_end(), &F8)?;

    p.legend_tag(4, 134, x.tag_keys)?;
    let rows = [
        (Key::Rec, x.rec_stop),
        (Key::Up, x.rec_mark),
        (Key::Down, if paused { x.rec_resume } else { x.rec_pause }),
    ];
    for (i, (key, label)) in rows.into_iter().enumerate() {
        let y = 152 + i as i32 * 16;
        p.key(4, y + 2, key)?;
        p.ink(27, y, label, &F8)?;
    }
    Ok(())
}

/// Stempel (Mittelpunkt `cx`, `cy`, Radius 21).
fn draw_stamp<D>(p: &mut Pen<'_, D>, cx: i32, cy: i32, kind: MessageKind) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    if matches!(kind, MessageKind::Error(_)) {
        p.disc(cx, cy, 21, INK)?;
        p.rect(cx - 2, cy - 12, 5, 16, PAPER)?;
        return p.rect(cx - 2, cy + 7, 5, 5, PAPER);
    }
    p.ring(cx, cy, 21, 3, INK)?;
    match kind {
        MessageKind::Saved => {
            for i in 0..8 {
                p.rect(cx - 11 + i, cy + i, 4, 4, INK)?;
            }
            for i in 0..15 {
                p.rect(cx - 4 + i, cy + 7 - i, 4, 4, INK)?;
            }
        }
        MessageKind::SyncStarted => {
            p.ring(cx, cy, 11, 3, INK)?;
            p.rect(cx, cy - 14, 13, 9, PAPER)?;
            for dy in -5i32..=5 {
                p.hline(cx - 1, cy - 11 + dy, 10 - dy.abs() * 10 / 6, 1, INK)?;
            }
        }
        MessageKind::WifiSetup | MessageKind::WebView => {
            // Funkfächer aus drei Bögen und Punkt.
            let oy = cy + 9;
            for r in [7, 12, 17] {
                let pixels = (oy - r - 1..oy).flat_map(move |y| {
                    (cx - r - 1..cx + r + 2).filter_map(move |px| {
                        let d2 = (px - cx).pow(2) + (y - oy).pow(2);
                        let ring = (r - 3) * (r - 3) < d2 && d2 <= r * r;
                        (ring && (px - cx).abs() <= oy - y).then_some(Pixel(Point::new(px, y), INK))
                    })
                });
                p.t.draw_iter(pixels)?;
            }
            p.disc(cx, oy, 3, INK)?;
        }
        MessageKind::Error(_) => {}
    }
    Ok(())
}

fn draw_message<D>(p: &mut Pen<'_, D>, x: &Texts, kind: MessageKind, data: &UiData<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    if let (MessageKind::WifiSetup, Some(access)) = (kind, data.info.setup) {
        return draw_setup_access(p, x, access);
    }
    if let (MessageKind::WebView, Some(access)) = (kind, data.info.web) {
        return draw_web_access(p, x, access);
    }
    let (title, detail) = match kind {
        MessageKind::Saved => (x.saved, x.saved_text),
        MessageKind::Error(error) => (
            x.error,
            match error {
                ErrorKind::NoCard => x.error_no_card,
                ErrorKind::CardFull => x.error_card_full,
                ErrorKind::NoWifi => x.error_no_wifi,
                ErrorKind::Other => x.error_other,
            },
        ),
        MessageKind::SyncStarted => (x.sync, x.sync_text),
        MessageKind::WifiSetup => (x.wifi_setup, x.wifi_setup_text),
        MessageKind::WebView => (x.web_view, x.web_view_text),
    };
    draw_stamp(p, 100, 52, kind)?;
    p.text_center(100, 84, title, &F12)?;
    p.paragraph(detail, 100, 118, &F7, 26, 14, 4, true)?;
    draw_footer(
        p,
        &[(&[Key::Up, Key::Down, Key::Rec], x.key_to_start)],
        None,
    )
}

/// Zugangsdaten des Einrichtungs-WLANs: Name, Passwort und Adresse der Seite.
fn draw_setup_access<D>(p: &mut Pen<'_, D>, x: &Texts, access: SetupAccess<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.ink(4, 22, x.wifi_setup, &F8)?;
    p.legend_tag(4, 42, x.tag_network)?;
    let ssid = truncate::<64>(access.ssid, 16);
    p.ink(4, 56, ssid.as_str(), &F12)?;
    p.legend_tag(4, 88, x.tag_password)?;
    p.frame(4, 102, 192, 40, 2, INK)?;
    let password = truncate::<64>(access.password, 11);
    p.text_center(100, 106, password.as_str(), &F16)?;
    p.ink(4, 152, crate::einrichtung::SETUP_URL, &F8)?;
    draw_footer(p, &[(&[Key::Up, Key::Down, Key::Rec], x.key_end)], None)
}

/// Zugang zur Web-Ansicht: Adresse im Heimnetz, IP-Adresse und PIN.
fn draw_web_access<D>(p: &mut Pen<'_, D>, x: &Texts, access: WebAccess<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.ink(4, 22, x.web_view, &F8)?;
    p.legend_tag(4, 42, x.tag_address)?;
    let host = truncate::<64>(access.host, 16);
    p.ink(4, 56, host.as_str(), &F12)?;
    p.legend_tag(4, 88, x.tag_pin)?;
    p.frame(4, 102, 192, 40, 2, INK)?;
    let pin = truncate::<64>(access.pin, 11);
    p.text_center(100, 106, pin.as_str(), &F16)?;
    let ip = truncate::<64>(access.ip, 24);
    p.ink(4, 152, ip.as_str(), &F8)?;
    draw_footer(p, &[(&[Key::Up, Key::Down, Key::Rec], x.key_end)], None)
}

fn draw_tasks<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>, selected: usize) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let len = data.tasks.len();
    if len == 0 {
        // Schlafendes Gesicht.
        p.ring(100, 56, 22, 3, INK)?;
        p.rect(88, 50, 8, 3, INK)?;
        p.rect(104, 50, 8, 3, INK)?;
        p.rect(94, 63, 12, 3, INK)?;
        p.ink(110, 38, "z", &F8)?;
        p.ink(120, 28, "Z", &F12)?;
        p.text_center(100, 92, x.no_tasks, &F12)?;
        return draw_footer(p, &[(&[Key::Rec], x.key_back)], None);
    }
    let selected = selected.min(len - 1);
    let first = page_start(selected, len);
    for (slot, index) in (first..len.min(first + ROWS_PER_PAGE)).enumerate() {
        let y = 19 + slot as i32 * 23;
        let sel = index == selected;
        let task = &data.tasks[index];
        if sel {
            select_bar(p, y, 21)?;
            p.rect(8, y + 5, 11, 11, PAPER)?;
            p.rect(10, y + 7, 7, 7, INK)?;
        } else {
            p.frame(8, y + 5, 11, 11, 2, INK)?;
        }
        let text_chars = if task.due.is_some() { 17 } else { 24 };
        let label = truncate::<96>(task.text, text_chars);
        p.text(26, y + 4, label.as_str(), &F7, fg(sel), false)?;
        if let Some(due) = task.due {
            let mut s = TextBuf::<8>::new();
            let _ = write!(s, "{:02}.{:02}.", due.day, due.month);
            boxed_text(p, 154, y + 4, 42, 13, s.as_str(), 4, sel)?;
        }
    }
    let page = page_text(x, selected, len);
    draw_footer(
        p,
        &[
            (&[Key::Up, Key::Down], x.key_select),
            (&[Key::Rec], x.key_back),
        ],
        Some(page.as_str()),
    )
}

fn draw_settings<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>, selected: usize) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let s = data.settings;
    let selected = selected.min(SETTINGS_ITEMS - 1);
    for r in 0..SETTINGS_ITEMS {
        let item = settings_item(r);
        let back = item == SettingsItem::Back;
        let y = 20 + r as i32 * 27 + if back { 6 } else { 0 };
        let sel = r == selected;
        let c = fg(sel);
        if back {
            p.dash(8, y - 6, 184, 2, 4, 4)?;
        }
        if sel {
            select_bar(p, y, 23)?;
        }
        let (label, value) = match item {
            SettingsItem::Rotation => (x.set_rotation, s.rotation.label()),
            SettingsItem::PowerSwitch => (
                x.set_power,
                match s.power_switch {
                    PowerSwitch::Button => x.button,
                    PowerSwitch::Slider => x.slider,
                },
            ),
            SettingsItem::Announcements => (x.set_voice, ""),
            SettingsItem::Controller => (
                x.set_display,
                match s.controller {
                    Controller::Jd79660 => "JD79660",
                    Controller::Ssd2681 => "SSD2681",
                    Controller::Ssd1681 => "SSD1681 S/W",
                },
            ),
            SettingsItem::Back => (x.set_back, ""),
        };
        p.text(10, y + 4, label, &F8, c, false)?;
        match item {
            SettingsItem::Back => {
                // Pfeil nach links.
                for i in 0..4 {
                    p.hline(172 + i, y + 11 - i, 1, 1, c)?;
                    p.hline(172 + i, y + 11 + i, 1, 1, c)?;
                }
                p.rect(172, y + 10, 18, 2, c)?;
            }
            SettingsItem::Announcements => {
                // Schalter mit Griff, dazu das Wort links davon.
                let on = s.announcements;
                p.round_rect(142, y + 5, 28, 14, 3, c)?;
                p.round_rect(144, y + 7, 24, 10, 2, c.invert())?;
                p.rect(if on { 156 } else { 145 }, y + 8, 10, 8, c)?;
                p.text_right(138, y + 4, if on { x.on } else { x.off }, &F8, c)?;
            }
            _ => {
                // Wertkasten rechtsbündig bis x 194, ausgewählt invertiert.
                let w = chars(value) * 8 + 10;
                let bx = 194 - w;
                if sel {
                    p.round_rect(bx, y + 3, w, 17, 2, PAPER)?;
                } else {
                    p.round_rect(bx, y + 3, w, 17, 2, INK)?;
                    p.round_rect(bx + 1, y + 4, w - 2, 15, 1, PAPER)?;
                }
                p.text(bx + 5, y + 4, value, &F8, INK, false)?;
            }
        }
    }
    draw_footer(
        p,
        &[
            (&[Key::Up, Key::Down], x.key_select),
            (&[Key::Rec], x.key_toggle),
        ],
        None,
    )
}

fn draw_info<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let info = data.info;
    let mut heap = TextBuf::<24>::new();
    let _ = write!(heap, "{} KB", info.free_heap_kb);
    let rows: [(&str, &str); 4] = [
        (x.tag_firmware, info.firmware),
        (x.tag_memory, heap.as_str()),
        (x.tag_ip, info.ip.unwrap_or(x.no_wifi)),
        (x.tag_host, info.host.unwrap_or(x.no_host)),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = 22 + i as i32 * 40;
        p.legend_tag(4, y, label)?;
        let value = truncate::<96>(value, 24);
        p.ink(4, y + 17, value.as_str(), &F8)?;
    }
    draw_footer(p, &[(&[Key::Up, Key::Down, Key::Rec], x.key_back)], None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::data::{Date, Info, NextItem, Plugin, Settings, Task};
    use crate::ui::framebuffer::{Framebuffer, Rotation};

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
                rotation: Rotation::Deg0,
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
                web: None,
            },
        }
    }

    #[test]
    fn wifi_setup_screen_shows_the_access_data() {
        let plugins = [Plugin { name: "Auto" }];
        let tasks = [];
        let mut data = sample(&plugins, &tasks);
        let screen = Screen::Message(MessageKind::WifiSetup);
        let mut without = Framebuffer::new(Rotation::Deg0);
        render_screen(screen, &data, &mut without).unwrap();
        data.info.setup = Some(SetupAccess {
            ssid: "Cerebro-A1B2",
            password: "k3mrx9q2ab",
        });
        let mut with = Framebuffer::new(Rotation::Deg0);
        render_screen(screen, &data, &mut with).unwrap();
        assert_ne!(without.as_bytes(), with.as_bytes());
    }

    #[test]
    fn web_view_screen_shows_address_and_pin() {
        let plugins = [Plugin { name: "Auto" }];
        let tasks = [];
        let mut data = sample(&plugins, &tasks);
        let screen = Screen::Message(MessageKind::WebView);
        let mut without = Framebuffer::new(Rotation::Deg0);
        render_screen(screen, &data, &mut without).unwrap();
        data.info.web = Some(WebAccess {
            host: "cerebro.local",
            ip: "192.168.178.23",
            pin: "042917",
        });
        let mut with = Framebuffer::new(Rotation::Deg0);
        render_screen(screen, &data, &mut with).unwrap();
        assert_ne!(without.as_bytes(), with.as_bytes());
        data.info.web = Some(WebAccess {
            host: "cerebro.local",
            ip: "192.168.178.23",
            pin: "042918",
        });
        let mut other = Framebuffer::new(Rotation::Deg0);
        render_screen(screen, &data, &mut other).unwrap();
        assert_ne!(with.as_bytes(), other.as_bytes(), "die PIN ist sichtbar");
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
            let mut fb = Framebuffer::new(Rotation::Deg0);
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
        let mut a = Framebuffer::new(Rotation::Deg0);
        let mut b = Framebuffer::new(Rotation::Deg180);
        let mut c = Framebuffer::new(Rotation::Deg270);
        render_screen(Screen::Start, &data, &mut a).unwrap();
        render_screen(Screen::Start, &data, &mut b).unwrap();
        render_screen(Screen::Start, &data, &mut c).unwrap();
        for (x, y) in [(0, 0), (5, 8), (100, 30), (199, 199)] {
            assert_eq!(a.is_black(x, y), b.is_black(199 - x, 199 - y));
            assert_eq!(a.is_black(x, y), c.is_black(y, 199 - x));
        }
    }

    #[test]
    fn menu_pages_show_page_number() {
        assert_eq!(page_text(&DE, 0, 12).as_str(), "Seite 1/2");
        assert_eq!(page_text(&DE, 7, 12).as_str(), "Seite 2/2");
        assert_eq!(page_text(&DE, 0, 0).as_str(), "Seite 1/1");
    }

    fn render_to_bytes(screen: Screen, data: &UiData<'_>) -> [u8; 5000] {
        let mut fb = Framebuffer::new(Rotation::Deg0);
        render_screen(screen, data, &mut fb).unwrap();
        *fb.as_bytes()
    }

    #[test]
    fn long_menu_label_is_cut_with_ellipsis() {
        let long = "Idee für Projekt Gewächshaus mit sehr langem Namen";
        let cut = "Idee für Projekt Ge…"; // 20 Zeichen, ohne Std-Markierung
        let screen = Screen::Menu { selected: 1 };
        let a = [Plugin { name: "Auto" }, Plugin { name: long }];
        let b = [Plugin { name: "Auto" }, Plugin { name: cut }];
        assert_eq!(
            render_to_bytes(screen, &sample(&a, &[])),
            render_to_bytes(screen, &sample(&b, &[]))
        );
        // Mit Standard-Markierung bleiben nur 16 Zeichen.
        let c = [
            Plugin { name: "Auto" },
            Plugin {
                name: "Idee für Projek…",
            },
        ];
        let mut with_mark = sample(&a, &[]);
        with_mark.default_plugin = 1;
        let mut expected = sample(&c, &[]);
        expected.default_plugin = 1;
        assert_eq!(
            render_to_bytes(screen, &with_mark),
            render_to_bytes(screen, &expected)
        );
    }

    #[test]
    fn long_task_and_start_texts_are_cut_to_their_boxes() {
        let plugins = [Plugin { name: "Auto" }];
        // Mit Datum 17 Zeichen, ohne 24.
        let long = [
            Task {
                text: "Steuererklärung Belege sortieren und abheften",
                due: Some(Date::new(2026, 12, 31)),
            },
            Task {
                text: "Steuererklärung Belege sortieren und abheften",
                due: None,
            },
        ];
        let cut = [
            Task {
                text: "Steuererklärung…",
                due: Some(Date::new(2026, 12, 31)),
            },
            Task {
                text: "Steuererklärung Belege…",
                due: None,
            },
        ];
        let screen = Screen::Tasks { selected: 0 };
        assert_eq!(
            render_to_bytes(screen, &sample(&plugins, &long)),
            render_to_bytes(screen, &sample(&plugins, &cut))
        );

        // Start: längster Termintext (2 × 24) und Briefing (5 × 27) laufen nicht über.
        let mut data = sample(&plugins, &[]);
        data.next = Some(NextItem {
            kind: NextKind::Task,
            time: None,
            text: "Ein sehr langer Text der über zwei Zeilen hinausgeht und gekürzt wird",
        });
        data.briefing = "Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort \
                         Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort";
        let mut cut = data;
        cut.next = Some(NextItem {
            kind: NextKind::Task,
            time: None,
            text: "Ein sehr langer Text der über zwei Zeilen hinausgeht und gekürzt wird",
        });
        assert_eq!(
            render_to_bytes(Screen::Start, &data),
            render_to_bytes(Screen::Start, &cut)
        );
        let last_line_has_ink = (0..200).any(|x| {
            let mut fb = Framebuffer::new(Rotation::Deg0);
            render_screen(Screen::Start, &data, &mut fb).unwrap();
            (170..184).any(|y| fb.is_black(x, y))
        });
        assert!(last_line_has_ink);
    }

    #[test]
    fn footer_texts_name_the_effect_of_each_key() {
        let plugins = [Plugin { name: "Auto" }];
        let data = sample(&plugins, &[]);
        // Fußzeile (y 188 bis 198) ist auf jedem Bildschirm außer der Aufnahme belegt,
        // links beginnt sie mit einem Tastensymbol bei x 4.
        let screens = [
            Screen::Start,
            Screen::Menu { selected: 0 },
            Screen::Message(MessageKind::Saved),
            Screen::Tasks { selected: 0 },
            Screen::Settings { selected: 0 },
            Screen::Info,
        ];
        for screen in screens {
            let mut fb = Framebuffer::new(Rotation::Deg0);
            render_screen(screen, &data, &mut fb).unwrap();
            assert!((188..199).any(|y| fb.is_black(8, y)), "{screen:?}");
            // Perforation unten: y 185 und 186, Strich bei x 8 bis 11.
            assert!(fb.is_black(8, 185) && fb.is_black(8, 186), "{screen:?}");
            assert!(!fb.is_black(12, 185), "{screen:?}");
        }
    }

    #[test]
    fn glyph_mapping_covers_umlauts_and_falls_back_to_question_mark() {
        let m = &super::super::fonts::F8.glyph_mapping;
        assert_eq!(m.index(' '), 0);
        assert_eq!(m.index('?'), 31);
        assert_ne!(m.index('ä'), m.index('?'));
        assert_ne!(m.index('…'), m.index('?'));
        assert_ne!(m.index('°'), m.index('?'));
        assert_ne!(m.index('·'), m.index('?'));
        assert_eq!(m.index('€'), m.index('?'));
        assert_eq!(m.index('…'), 191);
    }
}
