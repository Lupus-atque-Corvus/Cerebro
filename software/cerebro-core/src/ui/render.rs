//! Zeichnet die Bildschirme auf ein `DrawTarget` mit `BinaryColor`.
//!
//! Gestaltung „Etikett auf Perforation“ (Maßblatt in `docs/design/oberflaeche/`):
//! hochkant, nur Schwarz und Weiß, kein Dithering, Rand 4 px. Jeder Bildschirm
//! ist ein Zettel mit Perforationslinien oben und unten und Etiketten für
//! Gruppen. Die Tastenhinweise sitzen als Reiter am rechten Rand genau auf der
//! Höhe der Gerätetasten ([`KEY_UP_Y`], [`KEY_DOWN_Y`], [`KEY_REC_Y`]) und
//! teilen den Bildschirm in drei Felder. Alle Formen sind Rechtecke, Linien und
//! Rasterkreise. Schriften: [`super::fonts`], Texte: [`super::strings`].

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

/// Bildbreite und Bildmitte als Zeichenkoordinaten.
const W: i32 = super::framebuffer::WIDTH as i32;
const CENTER: i32 = W / 2;
/// Inhalt: x [`LEFT`] bis [`RIGHT`] (ausschließlich).
const LEFT: i32 = 4;
const RIGHT: i32 = W - LEFT;
/// Zeichen je Zeile im Inhalt (120 px): F7, F8, F12.
const N7: usize = 17;
const N8: usize = 15;
const N12: usize = 10;

/// Beginn der sichtbaren Fläche unter der Geräteoberkante und Pixelhöhe, in µm. Stand der
/// Bauraumstudie; am gezeichneten Gehäuse sind es 17,7 mm und die Tasten liegen bei 18,5, 31,8
/// und 55,9 mm. Der Versatz ist höchstens 1,4 mm, die Hinweise bleiben innerhalb der Kappen.
const VISIBLE_TOP_UM: i32 = 15_500;
const PIXEL_UM: i32 = 226;

/// Pixelzeile auf Höhe von `mm` unter der Geräteoberkante, gerundet.
const fn row_at_mm(mm: i32) -> i32 {
    (mm * 1000 - VISIBLE_TOP_UM + PIXEL_UM / 2) / PIXEL_UM
}

/// Mitte der Taste HOCH, 17 mm unter der Geräteoberkante.
pub const KEY_UP_Y: i32 = row_at_mm(17);
/// Mitte der Taste RUNTER, 30 mm unter der Geräteoberkante.
pub const KEY_DOWN_Y: i32 = row_at_mm(30);
/// Mitte der Taste REC, 55 mm unter der Geräteoberkante.
pub const KEY_REC_Y: i32 = row_at_mm(55);

/// Perforationslinien (je 2 px) und Oberkante der Statuszeile am unteren Rand.
const PERFORATION_TOP: i32 = 18;
const PERFORATION_BOTTOM: i32 = 281;
const STATUS_Y: i32 = 285;

/// Oberkante der Felder unter RUNTER und unter REC; jedes fasst [`ROWS_PER_FIELD`] Zeilen.
const FIELD_DOWN: i32 = KEY_DOWN_Y + 8;
const FIELD_REC: i32 = KEY_REC_Y + 8;
const ROW_H: i32 = 24;
const ROWS_PER_FIELD: usize = ROWS_PER_PAGE / 2;
/// Aufgaben sind zwei Zeilen hoch.
const TASKS_PER_PAGE: usize = ROWS_PER_PAGE / 2;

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
    draw_frame(&mut p, x, &data.header)?;
    match screen {
        Screen::Start => draw_start(&mut p, x, data),
        Screen::Menu { selected } => draw_menu(&mut p, x, data, selected),
        Screen::Recording {
            plugin,
            started,
            paused,
            markers,
        } => draw_recording(&mut p, x, data, plugin, started, paused, markers),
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

    /// Bitmap aus Text: `#` ist gesetzt.
    fn bitmap(&mut self, x: i32, y: i32, rows: &[&str], c: BinaryColor) -> Res<D> {
        let pixels = rows.iter().enumerate().flat_map(|(j, row)| {
            row.chars().enumerate().filter_map(move |(i, ch)| {
                (ch == '#').then_some(Pixel(Point::new(x + i as i32, y + j as i32), c))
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

    /// Invertiertes Etikett (F6, innen 3 px); gibt die rechte Kante zurück.
    fn tag(&mut self, y: i32, s: &str) -> Result<i32, D::Error> {
        let w = width_of(s, &F6) + 6;
        self.rect(LEFT, y, w, F6.character_size.height as i32 + 2, INK)?;
        self.text(LEFT + 3, y + 1, s, &F6, PAPER, false)?;
        Ok(LEFT + w)
    }

    /// Etikett, dahinter eine fein gepunktete Linie bis zum Rand.
    fn legend_tag(&mut self, y: i32, s: &str) -> Res<D> {
        let start = self.tag(y, s)? + 3;
        self.dash(start, y + 5, RIGHT - start, 2, 2, 2)
    }

    /// Perforationslinie mit Stanzkerben an beiden Rändern.
    fn perforation(&mut self, y: i32) -> Res<D> {
        self.dash(8, y, W - 16, 2, 4, 4)?;
        self.ring(0, y + 1, 5, 1, INK)?;
        self.ring(W - 1, y + 1, 5, 1, INK)
    }

    /// Reiter einer Taste auf deren Höhe, offen zum rechten Rand; gibt die linke Kante zurück.
    fn key(&mut self, key: Key) -> Result<i32, D::Error> {
        let (cy, w) = match key {
            Key::Up => (KEY_UP_Y, 12),
            Key::Down => (KEY_DOWN_Y, 12),
            Key::Rec => (KEY_REC_Y, 18),
        };
        let (x, y) = (W - w, cy - 5);
        // Zwei Pixel über den Rand hinaus: rechts bleiben Ecken und Rahmen unsichtbar.
        self.round_rect(x, y, w + 2, 11, 2, INK)?;
        self.round_rect(x + 1, y + 1, w + 2, 9, 1, PAPER)?;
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
            Key::Rec => self.disc(cx, cy, 3, INK)?,
        }
        Ok(x)
    }

    /// Tastenhinweis: Reiter und links davon die Wirkung als Wort. Gibt die linke
    /// Kante des Wortes zurück.
    fn hint(
        &mut self,
        key: Key,
        label: &str,
        font: &'static MonoFont<'static>,
    ) -> Result<i32, D::Error> {
        let xr = self.key(key)? - 2;
        let cy = match key {
            Key::Up => KEY_UP_Y,
            Key::Down => KEY_DOWN_Y,
            Key::Rec => KEY_REC_Y,
        };
        self.text_right(
            xr,
            cy - font.character_size.height as i32 / 2,
            label,
            font,
            INK,
        )?;
        Ok(xr - width_of(label, font))
    }

    /// Trennzeile auf Tastenhöhe: links Etikett oder nichts, rechts der Hinweis,
    /// dazwischen die gepunktete Linie, soweit Platz ist.
    fn divider(
        &mut self,
        key: Key,
        tag: Option<&str>,
        label: &str,
        font: &'static MonoFont<'static>,
    ) -> Res<D> {
        let end = self.hint(key, label, font)? - 3;
        let cy = if key == Key::Rec {
            KEY_REC_Y
        } else {
            KEY_DOWN_Y
        };
        let start = match tag {
            Some(tag) => self.tag(cy - 6, tag)? + 3,
            None => LEFT,
        };
        self.dash(start, cy - 1, end - start, 2, 2, 2)
    }

    /// Überschrift in F12; passt ein Wort nicht in [`N12`] Zeichen oder der Text nicht auf
    /// zwei Zeilen, in F8, damit kein Wort zerrissen wird. Gibt die Höhe zurück.
    fn heading(
        &mut self,
        s: &str,
        y: i32,
        max_lines: usize,
        centered: bool,
    ) -> Result<i32, D::Error> {
        let fits = s
            .split_inclusive([' ', '-', '.'])
            .all(|word| word.trim_end().chars().count() <= N12)
            && wrap(s, N12).nth(2).is_none();
        // F8 sitzt 4 px tiefer, damit einzeilige Titel beider Größen auf einer Höhe stehen.
        let (font, n, line_h, drop) = if fits {
            (&F12, N12, 24, 0)
        } else {
            (&F8, N8, 18, 4)
        };
        let x = if centered { CENTER } else { LEFT };
        let lines = self.paragraph(s, x, y + drop, font, n, line_h, max_lines, centered, INK)?;
        Ok(drop + line_h * lines)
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
        c: BinaryColor,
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
                let x = x - width_of(shown.as_str(), font) / 2;
                self.text(x, yy, shown.as_str(), font, c, false)?;
            } else {
                self.text(x, yy, shown.as_str(), font, c, false)?;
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
// Rahmen: Akku, Perforationen, Statuszeile

/// Mikrofon-Symbol 7 × 8 für wartende Aufnahmen.
const MIC: [&str; 8] = [
    "..###..", "..###..", "..###..", "#.###.#", "#.###.#", ".#####.", "...#...", "..###..",
];

/// WLAN-Symbol 11 × 8: vier Balken, ohne Verbindung zwei Balken und ein Kreuz.
const WIFI: [&str; 8] = [
    ".........##",
    ".........##",
    "......##.##",
    "......##.##",
    "...##.##.##",
    "...##.##.##",
    "##.##.##.##",
    "##.##.##.##",
];
const WIFI_OFF: [&str; 8] = [
    "......#...#",
    ".......#.#.",
    "........#..",
    ".......#.#.",
    "...##.#...#",
    "...##......",
    "##.##......",
    "##.##......",
];

/// Auf jedem Bildschirm: oben links der Akku (rechts davon steht der Hinweis für
/// HOCH), unten WLAN, wartende Aufnahmen und Stand.
fn draw_frame<D>(p: &mut Pen<'_, D>, x: &Texts, header: &Header) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    // Akku: Rahmen 15 × 8, Nippel, Füllung innen 11 px breit nach Prozent.
    p.frame(LEFT, 3, 15, 8, 1, INK)?;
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
    p.perforation(PERFORATION_TOP)?;
    p.perforation(PERFORATION_BOTTOM)?;

    let wifi = if header.wifi { &WIFI } else { &WIFI_OFF };
    p.bitmap(7, STATUS_Y, wifi, INK)?;

    // Wartende Aufnahmen: Mikrofon und Zahl.
    if header.pending > 0 {
        p.bitmap(21, STATUS_Y, &MIC, INK)?;
        let mut n = TextBuf::<8>::new();
        if header.pending > 99 {
            n.push_str("99+");
        } else {
            let _ = write!(n, "{}", header.pending);
        }
        p.ink(30, STATUS_Y, n.as_str(), &F6)?;
    }

    // Stand der Daten statt laufender Uhr.
    if let Some(stand) = header.stand {
        let mut s = TextBuf::<24>::new();
        let _ = write!(s, "{} {}", x.stand, fmt_time(stand).as_str());
        p.text_right(W - 7, STATUS_Y, s.as_str(), &F6, INK)?;
    }
    Ok(())
}

fn page_text(x: &Texts, selected: usize, len: usize, per_page: usize) -> TextBuf<24> {
    let pages = len.div_ceil(per_page).max(1);
    let page = (selected / per_page).min(pages - 1) + 1;
    let mut b = TextBuf::new();
    let _ = write!(b, "{} {page}/{pages}", x.page);
    b
}

// ---------------------------------------------------------------------------
// Listen

/// Rahmen einer Liste: Titel im oberen Feld, darunter die Seite, dazu die Hinweise.
fn draw_list_frame<D>(
    p: &mut Pen<'_, D>,
    x: &Texts,
    title: &str,
    page: Option<&str>,
    rec: &str,
) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.hint(Key::Up, x.key_select, &F6)?;
    p.heading(title, 27, 1, false)?;
    p.divider(Key::Down, page, x.key_select, &F6)?;
    p.divider(Key::Rec, None, rec, &F6)
}

/// Oberkante der Listenzeile `slot`; die Zeilen verteilen sich auf beide Felder.
const fn row_y(slot: usize, rows_per_field: usize, row_h: i32) -> i32 {
    let field = if slot < rows_per_field {
        FIELD_DOWN
    } else {
        FIELD_REC
    };
    field + (slot % rows_per_field) as i32 * row_h
}

/// Auswahlbalken über die Breite, Ecken mit Radius 3 gerundet.
fn select_bar<D>(p: &mut Pen<'_, D>, y: i32, h: i32) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.round_rect(1, y, W - 2, h, 3, INK)
}

/// Farbe des Inhalts: invertiert auf dem Auswahlbalken.
const fn fg(selected: bool) -> BinaryColor {
    if selected { PAPER } else { INK }
}

// ---------------------------------------------------------------------------
// Bildschirme

fn draw_start<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.hint(Key::Up, x.key_briefing, &F6)?;

    // Kalenderblatt mit zwei Ringlöchern, daneben Wochentag und Monat.
    p.rect(LEFT, 25, 36, 28, INK)?;
    p.rect(10, 26, 3, 3, PAPER)?;
    p.rect(31, 26, 3, 3, PAPER)?;
    let mut day = TextBuf::<4>::new();
    match data.today {
        Some(date) => {
            let _ = write!(day, "{}", date.day);
            p.ink(44, 24, date.weekday().name_de(), &F8)?;
            p.ink(44, 40, date.month_name_de(), &F7)?;
        }
        None => {
            day.push_str("--");
            p.paragraph(x.clock_unset, 44, 24, &F8, 10, 16, 2, false, INK)?;
        }
    }
    let day_x = LEFT + 18 - chars(day.as_str()) * 6;
    p.text(day_x, 29, day.as_str(), &F12, PAPER, false)?;

    // Nächster Termin oder nächste Aufgabe.
    let mut label = TextBuf::<40>::new();
    let text = match data.next {
        Some(next) => {
            let kind = match next.kind {
                NextKind::Task => x.tag_task,
                NextKind::Appointment => x.tag_appointment,
            };
            let day = next.date.filter(|d| data.today != Some(*d));
            // Für Art und Tag zusammen ist neben dem Tastenhinweis kein Platz.
            let _ = match (day, next.time) {
                (Some(d), Some(t)) => {
                    write!(
                        label,
                        "{:02}.{:02}. {}",
                        d.day,
                        d.month,
                        fmt_time(t).as_str()
                    )
                }
                (Some(d), None) => write!(label, "{:02}.{:02}.", d.day, d.month),
                (None, Some(t)) => write!(label, "{kind} {}", fmt_time(t).as_str()),
                (None, None) => label.write_str(kind),
            };
            next.text
        }
        None => {
            label.push_str(x.tag_next_none);
            x.nothing_planned
        }
    };
    p.divider(Key::Down, Some(label.as_str()), x.key_menu, &F6)?;
    p.paragraph(text, LEFT, FIELD_DOWN + 3, &F8, N8, 18, 5, false, INK)?;

    // Kurzfassung des Tagesbriefings.
    p.divider(Key::Rec, Some(x.tag_briefing), x.key_record, &F6)?;
    let briefing = if data.briefing.trim().is_empty() {
        x.no_briefing
    } else {
        data.briefing
    };
    p.paragraph(briefing, LEFT, FIELD_REC + 1, &F7, N7, 13, 7, false, INK)?;
    Ok(())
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

/// Stern 9 × 9: Standard-Plugin im Menü.
const STAR: [&str; 9] = [
    "....#....",
    "....#....",
    "...###...",
    "#########",
    ".#######.",
    "..#####..",
    "..#####..",
    ".###.###.",
    ".#.....#.",
];

fn draw_menu<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>, selected: usize) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let len = menu_len(data);
    let selected = selected.min(len.saturating_sub(1));
    let page = page_text(x, selected, len, ROWS_PER_PAGE);
    // Auf einem Plugin startet REC sofort die Aufnahme.
    let rec = match menu_item(data, selected) {
        MenuItem::Plugin(_) => x.key_record,
        _ => x.key_open,
    };
    draw_list_frame(p, x, x.key_menu, Some(page.as_str()), rec)?;
    let first = selected / ROWS_PER_PAGE * ROWS_PER_PAGE;
    for (slot, index) in (first..len.min(first + ROWS_PER_PAGE)).enumerate() {
        let y = row_y(slot, ROWS_PER_FIELD, ROW_H);
        let sel = index == selected;
        let item = menu_item(data, index);
        if sel {
            select_bar(p, y, 22)?;
        }
        let is_default = matches!(item, MenuItem::Plugin(i) if i == data.default_plugin);
        let max_chars = if is_default { N8 - 2 } else { N8 };
        let label = truncate::<96>(menu_label(x, data, item), max_chars);
        p.text(LEFT, y + 3, label.as_str(), &F8, fg(sel), false)?;
        if is_default {
            p.bitmap(RIGHT - 9, y + 6, &STAR, fg(sel))?;
        }
    }
    Ok(())
}

fn draw_recording<D>(
    p: &mut Pen<'_, D>,
    x: &Texts,
    data: &UiData<'_>,
    plugin: usize,
    started: Time,
    paused: bool,
    markers: usize,
) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.hint(Key::Up, x.rec_mark, &F8)?;
    let toggle = if paused { x.rec_resume } else { x.rec_pause };
    p.divider(Key::Down, None, toggle, &F8)?;
    p.divider(Key::Rec, None, x.rec_stop, &F8)?;

    // Banner: REC schwarz mit Punkt, PAUSE nur Umriss mit Balken.
    p.rect(LEFT, 25, RIGHT - LEFT, 31, INK)?;
    if paused {
        p.rect(6, 27, RIGHT - LEFT - 4, 27, PAPER)?;
        p.rect(12, 31, 6, 19, INK)?;
        p.rect(22, 31, 6, 19, INK)?;
        p.text(36, 24, x.pause, &F16, INK, true)?;
    } else {
        p.disc(27, 40, 8, PAPER)?;
        p.ring(27, 40, 13, 2, PAPER)?;
        p.text(54, 24, x.rec, &F16, PAPER, true)?;
    }

    let name = data.plugins.get(plugin).map_or(x.key_record, |pl| pl.name);
    let height = p.heading(name, FIELD_DOWN + 6, 3, false)?;
    // Uhrzeit groß, das Wort davor auf derselben Grundlinie.
    let y = FIELD_DOWN + 6 + height + 4;
    let w = p.ink(LEFT, y + 6, x.since, &F8)?;
    p.ink(LEFT + w + 6, y, fmt_time(started).as_str(), &F12)?;

    if markers > 0 {
        let mut s = TextBuf::<16>::new();
        let _ = write!(s, "{markers} {}", x.tag_markers);
        p.tag(KEY_REC_Y + 10, s.as_str())?;
    }

    // Tonwelle als Bild für „läuft“, bei Pause eine flache Linie.
    for i in 0..15 {
        let h = if paused {
            2
        } else {
            [12, 26, 44, 20, 34, 58, 30, 16, 48, 70, 38, 22, 52, 28, 10][i as usize]
        };
        p.rect(LEFT + 2 + i * 8, 230 - h / 2, 4, h, INK)?;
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
    // Jede Taste führt zum Start: alle Reiter, das Wort einmal bei REC.
    p.key(Key::Up)?;
    p.key(Key::Down)?;
    p.divider(Key::Rec, None, x.key_to_start, &F6)?;
    draw_stamp(p, CENTER, 74, kind)?;
    p.heading(title, 108, 2, true)?;
    p.paragraph(detail, CENTER, FIELD_REC + 6, &F7, N7, 14, 6, true, INK)?;
    Ok(())
}

/// Seite mit Zugangsdaten: Titel, zwei Etiketten auf Tastenhöhe, alle Tasten beenden.
fn draw_access_frame<D>(
    p: &mut Pen<'_, D>,
    x: &Texts,
    title: &str,
    first: &str,
    second: &str,
) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    p.hint(Key::Up, x.key_end, &F6)?;
    p.ink(LEFT, 31, title, &F8)?;
    p.divider(Key::Down, Some(first), x.key_end, &F6)?;
    p.divider(Key::Rec, Some(second), x.key_end, &F6)
}

/// Zugangsdaten des Einrichtungs-WLANs: Name, Passwort und Adresse der Seite.
fn draw_setup_access<D>(p: &mut Pen<'_, D>, x: &Texts, access: SetupAccess<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    draw_access_frame(p, x, x.wifi_setup, x.tag_network, x.tag_password)?;
    p.paragraph(
        access.ssid,
        LEFT,
        FIELD_DOWN + 4,
        &F12,
        N12,
        24,
        3,
        false,
        INK,
    )?;
    // Zehn Zeichen in F16 passen nicht nebeneinander: zwei Zeilen zu fünf.
    p.frame(LEFT, FIELD_REC + 1, RIGHT - LEFT, 70, 2, INK)?;
    p.paragraph(
        access.password,
        CENTER,
        FIELD_REC + 4,
        &F16,
        5,
        32,
        2,
        true,
        INK,
    )?;
    let url = crate::einrichtung::SETUP_URL;
    let url = url.strip_prefix("http://").unwrap_or(url);
    p.ink(LEFT, 260, url, &F8)?;
    Ok(())
}

/// Zugang zur Web-Ansicht: Adresse im Heimnetz, IP-Adresse und PIN.
fn draw_web_access<D>(p: &mut Pen<'_, D>, x: &Texts, access: WebAccess<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    draw_access_frame(p, x, x.web_view, x.tag_address, x.tag_pin)?;
    let height = 24
        * p.paragraph(
            access.host,
            LEFT,
            FIELD_DOWN + 4,
            &F12,
            N12,
            24,
            2,
            false,
            INK,
        )?;
    let ip = truncate::<64>(access.ip, N8);
    p.ink(LEFT, FIELD_DOWN + 4 + height + 8, ip.as_str(), &F8)?;
    p.frame(LEFT, FIELD_REC + 6, RIGHT - LEFT, 40, 2, INK)?;
    let pin = truncate::<64>(access.pin, 7);
    p.text_center(CENTER, FIELD_REC + 10, pin.as_str(), &F16)
}

fn draw_tasks<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>, selected: usize) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let len = data.tasks.len();
    if len == 0 {
        // Schlafendes Gesicht, Mitte (cx, cy).
        let (cx, cy) = (CENTER, 74);
        p.ring(cx, cy, 22, 3, INK)?;
        p.rect(cx - 12, cy - 6, 8, 3, INK)?;
        p.rect(cx + 4, cy - 6, 8, 3, INK)?;
        p.rect(cx - 6, cy + 7, 12, 3, INK)?;
        p.ink(cx + 17, cy - 31, "z", &F8)?;
        p.ink(cx + 26, cy - 47, "Z", &F12)?;
        p.heading(x.no_tasks, 108, 2, true)?;
        return p.divider(Key::Rec, None, x.key_back, &F6);
    }
    let selected = selected.min(len - 1);
    let page = page_text(x, selected, len, TASKS_PER_PAGE);
    draw_list_frame(p, x, x.menu_tasks, Some(page.as_str()), x.key_back)?;
    p.tag(KEY_REC_Y - 6, x.tag_hold_done)?;
    let first = selected / TASKS_PER_PAGE * TASKS_PER_PAGE;
    for (slot, index) in (first..len.min(first + TASKS_PER_PAGE)).enumerate() {
        let y = row_y(slot, TASKS_PER_PAGE / 2, 2 * ROW_H);
        let sel = index == selected;
        let task = &data.tasks[index];
        if sel {
            select_bar(p, y, 46)?;
            p.rect(LEFT, y + 5, 11, 11, PAPER)?;
            p.rect(LEFT + 2, y + 7, 7, 7, INK)?;
        } else {
            p.frame(LEFT, y + 5, 11, 11, 2, INK)?;
        }
        // Text neben dem Kästchen, mit Fälligkeit zwei Zeilen, sonst drei.
        let lines = if task.due.is_some() { 2 } else { 3 };
        p.paragraph(task.text, 19, y + 3, &F7, N8, 13, lines, false, fg(sel))?;
        if let Some(due) = task.due {
            let mut s = TextBuf::<8>::new();
            let _ = write!(s, "{:02}.{:02}.", due.day, due.month);
            p.text_right(RIGHT, y + 31, s.as_str(), &F7, fg(sel))?;
        }
    }
    Ok(())
}

fn draw_settings<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>, selected: usize) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let s = data.settings;
    let selected = selected.min(SETTINGS_ITEMS - 1);
    let rec = match settings_item(selected) {
        SettingsItem::Back => x.key_back,
        _ => x.key_toggle,
    };
    draw_list_frame(p, x, x.menu_settings, None, rec)?;
    for r in 0..SETTINGS_ITEMS {
        let item = settings_item(r);
        // Zwei Zeilen hoch, wo Beschriftung und Wert nicht nebeneinander passen.
        let (label, value, y, tall) = match item {
            SettingsItem::Rotation => (
                x.set_rotation,
                if s.rotate_180 { "180°" } else { "0°" },
                FIELD_DOWN,
                false,
            ),
            SettingsItem::PowerSwitch => (
                x.set_power,
                match s.power_switch {
                    PowerSwitch::Button => x.button,
                    PowerSwitch::Slider => x.slider,
                },
                FIELD_DOWN + ROW_H,
                true,
            ),
            SettingsItem::Announcements => (
                x.set_voice,
                if s.announcements { x.on } else { x.off },
                FIELD_DOWN + 3 * ROW_H,
                false,
            ),
            SettingsItem::Controller => (
                x.set_display,
                match s.controller {
                    Controller::Ssd1680 => "SSD1680",
                    Controller::Ssd2681 => "SSD2681",
                    Controller::Jd79660 => "JD79660",
                },
                FIELD_REC,
                true,
            ),
            SettingsItem::Back => (x.set_back, "", FIELD_REC + 2 * ROW_H + 6, false),
        };
        let sel = r == selected;
        let c = fg(sel);
        let h = if tall { 2 * ROW_H } else { ROW_H } - 2;
        if sel {
            select_bar(p, y, h)?;
        }
        p.text(LEFT + 2, y + 3, label, &F8, c, false)?;
        let vy = y + h - 20;
        match item {
            SettingsItem::Back => {
                p.dash(8, y - 5, W - 16, 2, 4, 4)?;
                // Pfeil nach links.
                let ax = RIGHT - 20;
                for i in 0..4 {
                    p.hline(ax + i, y + 11 - i, 1, 1, c)?;
                    p.hline(ax + i, y + 11 + i, 1, 1, c)?;
                }
                p.rect(ax, y + 10, 18, 2, c)?;
            }
            SettingsItem::Announcements => {
                // Schalter mit Griff, dazu das Wort links davon.
                let sx = RIGHT - 30;
                p.round_rect(sx, y + 4, 28, 14, 3, c)?;
                p.round_rect(sx + 2, y + 6, 24, 10, 2, c.invert())?;
                p.rect(sx + if s.announcements { 14 } else { 3 }, y + 7, 10, 8, c)?;
                p.text_right(sx - 3, y + 3, value, &F8, c)?;
            }
            _ => {
                // Wertkasten rechtsbündig, ausgewählt invertiert.
                let w = width_of(value, &F8) + 10;
                let bx = RIGHT - 2 - w;
                if sel {
                    p.round_rect(bx, vy + 1, w, 17, 2, PAPER)?;
                } else {
                    p.round_rect(bx, vy + 1, w, 17, 2, INK)?;
                    p.round_rect(bx + 1, vy + 2, w - 2, 15, 1, PAPER)?;
                }
                p.text(bx + 5, vy + 2, value, &F8, INK, false)?;
            }
        }
    }
    Ok(())
}

fn draw_info<D>(p: &mut Pen<'_, D>, x: &Texts, data: &UiData<'_>) -> Res<D>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let info = data.info;
    let mut heap = TextBuf::<24>::new();
    let _ = write!(heap, "{} KB", info.free_heap_kb);
    p.hint(Key::Up, x.key_back, &F6)?;
    p.heading(x.menu_info, 27, 1, false)?;
    p.divider(Key::Down, Some(x.tag_firmware), x.key_back, &F6)?;
    p.paragraph(
        info.firmware,
        LEFT,
        FIELD_DOWN + 4,
        &F8,
        N8,
        16,
        2,
        false,
        INK,
    )?;
    p.legend_tag(124, x.tag_memory)?;
    p.ink(LEFT, 140, heap.as_str(), &F8)?;
    p.divider(Key::Rec, Some(x.tag_ip), x.key_back, &F6)?;
    let ip = truncate::<64>(info.ip.unwrap_or(x.no_wifi), N8);
    p.ink(LEFT, FIELD_REC + 4, ip.as_str(), &F8)?;
    p.legend_tag(220, x.tag_host)?;
    p.paragraph(
        info.host.unwrap_or(x.no_host),
        LEFT,
        236,
        &F8,
        N8,
        16,
        2,
        false,
        INK,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::data::{Date, Info, NextItem, Plugin, Settings, Task};
    use crate::ui::framebuffer::{BYTES, Framebuffer, HEIGHT, WIDTH};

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
                date: Some(Date::new(2026, 12, 12)),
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
                controller: Controller::Ssd1680,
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
    fn web_view_screen_shows_address_and_pin() {
        let plugins = [Plugin { name: "Auto" }];
        let tasks = [];
        let mut data = sample(&plugins, &tasks);
        let screen = Screen::Message(MessageKind::WebView);
        let mut without = Framebuffer::new(false);
        render_screen(screen, &data, &mut without).unwrap();
        data.info.web = Some(WebAccess {
            host: "cerebro.local",
            ip: "192.168.178.23",
            pin: "042917",
        });
        let mut with = Framebuffer::new(false);
        render_screen(screen, &data, &mut with).unwrap();
        assert_ne!(without.as_bytes(), with.as_bytes());
        data.info.web = Some(WebAccess {
            host: "cerebro.local",
            ip: "192.168.178.23",
            pin: "042918",
        });
        let mut other = Framebuffer::new(false);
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
                markers: 1,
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
            // Der Rahmen allein (Akku, Perforationen, Statuszeile) bringt rund 500.
            assert!(black > 1_000, "{screen:?}: {black}");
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
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                assert_eq!(
                    a.is_black(x, y),
                    b.is_black(WIDTH - 1 - x, HEIGHT - 1 - y),
                    "{x},{y}"
                );
            }
        }
    }

    #[test]
    fn menu_pages_show_page_number() {
        assert_eq!(page_text(&DE, 7, 12, 8).as_str(), "Seite 1/2");
        assert_eq!(page_text(&DE, 8, 12, 8).as_str(), "Seite 2/2");
        assert_eq!(page_text(&DE, 0, 0, 8).as_str(), "Seite 1/1");
    }

    fn render_to_bytes(screen: Screen, data: &UiData<'_>) -> [u8; BYTES] {
        let mut fb = Framebuffer::new(false);
        render_screen(screen, data, &mut fb).unwrap();
        *fb.as_bytes()
    }

    #[test]
    fn long_menu_label_is_cut_with_ellipsis() {
        let long = "Idee für Projekt Gewächshaus mit sehr langem Namen";
        let cut = "Idee für Proje…"; // 15 Zeichen, ohne Stern
        let screen = Screen::Menu { selected: 1 };
        let a = [Plugin { name: "Auto" }, Plugin { name: long }];
        let b = [Plugin { name: "Auto" }, Plugin { name: cut }];
        assert_eq!(
            render_to_bytes(screen, &sample(&a, &[])),
            render_to_bytes(screen, &sample(&b, &[]))
        );
        // Mit dem Stern des Standard-Plugins bleiben 13 Zeichen.
        let c = [
            Plugin { name: "Auto" },
            Plugin {
                name: "Idee für Pro…",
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
        // Mit Datum zwei Zeilen, ohne drei.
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
                text: "Steuererklärung Belege…",
                due: Some(Date::new(2026, 12, 31)),
            },
            Task {
                text: "Steuererklärung Belege sortieren und…",
                due: None,
            },
        ];
        let screen = Screen::Tasks { selected: 0 };
        assert_eq!(
            render_to_bytes(screen, &sample(&plugins, &long)),
            render_to_bytes(screen, &sample(&plugins, &cut))
        );

        // Start: Termin und Briefing bleiben über dem REC-Hinweis und der Perforation.
        let mut data = sample(&plugins, &[]);
        let long = "Donaudampfschifffahrt Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort \
                    Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort \
                    Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort Wort";
        data.next = Some(NextItem {
            kind: NextKind::Task,
            date: None,
            time: None,
            text: long,
        });
        data.briefing = long;
        let mut fb = Framebuffer::new(false);
        render_screen(Screen::Start, &data, &mut fb).unwrap();
        let ink = |y: i32| (8..WIDTH - 8).any(|x| fb.is_black(x, y as u32));
        assert!((FIELD_DOWN + 75..FIELD_DOWN + 93).any(ink), "fünfte Zeile");
        assert!(!(FIELD_DOWN + 93..KEY_REC_Y - 6).any(ink));
        assert!((FIELD_REC + 79..FIELD_REC + 92).any(ink), "siebte Zeile");
        assert!(!(FIELD_REC + 92..PERFORATION_BOTTOM - 1).any(ink));
    }

    #[test]
    fn key_hints_sit_at_the_height_of_the_buttons() {
        // 17, 30 und 55 mm unter der Geräteoberkante, Bild ab 15,5 mm, 0,226 mm je Pixel.
        assert_eq!([KEY_UP_Y, KEY_DOWN_Y, KEY_REC_Y], [7, 64, 175]);
        let plugins = [Plugin { name: "Auto" }];
        let tasks = [Task {
            text: "Milch",
            due: None,
        }];
        let data = sample(&plugins, &tasks);
        let recording = Screen::Recording {
            plugin: 0,
            started: Time::new(9, 0),
            paused: false,
            markers: 0,
        };
        let screens = [
            Screen::Start,
            Screen::Menu { selected: 0 },
            recording,
            Screen::Message(MessageKind::Saved),
            Screen::Tasks { selected: 0 },
            Screen::Settings { selected: 0 },
            Screen::Info,
        ];
        for screen in screens {
            let mut fb = Framebuffer::new(false);
            render_screen(screen, &data, &mut fb).unwrap();
            for key in [KEY_UP_Y, KEY_DOWN_Y, KEY_REC_Y] {
                // Rahmen des Reiters am rechten Rand, dazwischen weiß.
                let edge = |y: i32| fb.is_black(WIDTH - 1, y as u32);
                assert!(edge(key - 5) && edge(key + 5), "{screen:?} {key}");
                assert!(!(key - 4..key + 5).any(edge), "{screen:?} {key}");
            }
        }
    }

    #[test]
    fn rec_hint_names_what_rec_does_with_the_selection() {
        let plugins = [Plugin { name: "Auto" }];
        let data = sample(&plugins, &[]);
        let hint = |screen| {
            let bytes = render_to_bytes(screen, &data);
            let row = WIDTH as usize / 8;
            bytes[(KEY_REC_Y - 5) as usize * row..(KEY_REC_Y + 5) as usize * row].to_vec()
        };
        // Plugin: „Aufnahme“, fester Eintrag: „öffnen“.
        let menu = |selected| hint(Screen::Menu { selected });
        assert_ne!(menu(0), menu(1));
        assert_eq!(menu(1), menu(2));
        // Letzter Eintrag „Zurück“, sonst „umschalten“.
        let settings = |selected| hint(Screen::Settings { selected });
        assert_ne!(settings(0), settings(SETTINGS_ITEMS - 1));
        assert_eq!(settings(0), settings(1));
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
        assert_eq!(m.index('…'), 191);
        assert_eq!(m.index('€'), 192);
        // Typografische Zeichen aus KI-Texten erscheinen einfach statt als „?“.
        assert_eq!(m.index('„'), m.index('"'));
        assert_eq!(m.index('’'), m.index('\''));
        assert_eq!(m.index('–'), m.index('-'));
        assert_eq!(m.index('中'), m.index('?'));
    }
}
