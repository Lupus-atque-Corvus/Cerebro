//! Treiber für das alte E-Paper-Panel GDEM0154F61H mit Controller SSD2681; das
//! neue Panel (GDEY029T94, SSD1680) hat seinen Treiber in [`bw`].
//!
//! **Fällt mit Rev K weg, sobald das neue Panel am Board läuft** (alles außer
//! [`Port`], [`Error`] und den Grenzen, die [`bw`] mitbenutzt). Bis dahin per
//! Einstellung wählbar; es zeigt nur einen Ausschnitt, siehe [`pack_framebuffer`].
//!
//! Befehlsfolgen nach der Herstellersequenz (Spezifikation F61H, Abschnitt
//! 10.2) und `docs/software/display-ssd2681.md`. Die Hardware steckt hinter
//! dem Trait [`Port`]; der Treiber läuft so auch im Test auf dem PC.
//!
//! Sicherheit: Jeder Befehl geht durch [`ALLOWED`]. Nur dort aufgeführte
//! Kombinationen aus Befehl und Daten werden gesendet. OTP/MTP-Befehle
//! (0x90, 0x91, 0xA2), VCOM-Programmierung und PSR stehen nicht darin.
//! Wartet der Treiber länger als [`BUSY_TIMEOUT_MS`] auf BUSY, schaltet er
//! das Panel stromlos und sendet nichts mehr.
//!
//! Herkunft der Bytefolge: Beispielcode von Good Display als Referenz,
//! lizenzklarer Beleg Waveshare `epd1in54g_V2.py` (MIT), siehe `NOTICE.md`.

#![cfg_attr(not(test), no_std)]

pub mod bw;

use cerebro_core::ui::display::{Capabilities, Display};
use cerebro_core::ui::framebuffer::{Area, Framebuffer, HEIGHT, WIDTH};

/// Breite und Höhe des Panels in Pixeln.
pub const SIZE: usize = 200;

/// Größe eines Bildes im Panelformat: 2 Bit je Pixel, 4 Pixel je Byte.
pub const FRAME_BYTES: usize = SIZE * SIZE / 4;

/// Längste Wartezeit auf das Ende von BUSY in ms (Entscheidung Traum 17.12.2026).
pub const BUSY_TIMEOUT_MS: u64 = 60_000;

/// Wartezeit auf den Wechsel von BUSY nach LOW bei gewöhnlichen Befehlen in ms.
const BUSY_FALL_MS: u64 = 10;

/// Wartezeit auf BUSY LOW nach DRF in ms. Fällt BUSY nicht, ist die Messung ungültig.
const DRF_FALL_MS: u64 = 2_000;

/// Dauer der Versorgung vor dem Reset in ms (Datenblatt: mindestens 20 ms).
const POWER_SETTLE_MS: u32 = 25;

/// Befehle, die der Treiber senden darf, jeweils mit den erlaubten Datenbytes.
///
/// 0x10 DTM kommt nicht vor, die Bilddaten laufen über `Epd::send_frame`.
/// 0x83 PTLW kommt nicht vor, seine Parameter prüft `Partial::ptlw_bytes`.
pub const ALLOWED: &[(u8, &[u8])] = &[
    (0x02, &[0x00]), // POF mit Pflicht-Datenbyte
    (0x04, &[]),     // PON
    (0x07, &[0xA5]), // DSLP mit Prüfcode
    (0x12, &[0x00]), // DRF
    (0xA5, &[]),     // nur im schnellen Modus, ohne Daten (undokumentiert, Herstellerfolge)
    (0xE0, &[0x02]), // CCSET
    (0xE6, &[0x5C]), // TSSET, schneller Modus F61H
    (0xE9, &[0x01]), // undokumentiert, Herstellervorgabe
    (0xEF, &[0x01]), // undokumentiert, nur schneller Modus
    (0xEF, &[0x00]), // undokumentiert, nur schneller Modus
    (0xF6, &[0x24]), // undokumentiert, nur schneller Modus
];

/// Farbcode im Panelformat (Beispielcode Good Display, am Board zu bestätigen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// 0b00
    Black = 0,
    /// 0b01
    White = 1,
    /// 0b10
    Yellow = 2,
    /// 0b11
    Red = 3,
}

/// Füllt `buf` (genau [`FRAME_BYTES`]) im Panelformat: erstes Pixel in D7:D6.
///
/// `color(x, y)` mit Ursprung oben links.
///
/// # Panics
///
/// Wenn `buf` nicht [`FRAME_BYTES`] lang ist.
pub fn fill_frame(buf: &mut [u8], color: impl Fn(usize, usize) -> Color) {
    assert_eq!(buf.len(), FRAME_BYTES, "Bildpuffer hat falsche Größe");
    for (i, byte) in buf.iter_mut().enumerate() {
        let (y, x0) = (i / (SIZE / 4), (i % (SIZE / 4)) * 4);
        *byte = (0..4).fold(0, |acc, k| (acc << 2) | color(x0 + k, y) as u8);
    }
}

/// Zugriff auf die Hardware. Pegel sind elektrisch, die Umkehrungen
/// (GPIO6 LOW = Panel an) erledigt die Implementierung.
pub trait Port {
    /// Schaltet die Panel-Versorgung (GPIO6). Beim Abschalten gehen auch alle
    /// Steuerleitungen auf LOW, sonst speisen sie das stromlose Panel.
    fn set_power(&mut self, on: bool);
    /// Setzt die Reset-Leitung (GPIO9) auf HIGH oder LOW.
    fn set_reset(&mut self, high: bool);
    /// Pegel von BUSY (GPIO8). SSD2681: LOW = beschäftigt, SSD1680: HIGH.
    fn busy_high(&mut self) -> bool;
    /// Sendet ein Befehlsbyte (D/C LOW).
    fn command(&mut self, cmd: u8);
    /// Sendet Datenbytes (D/C HIGH).
    fn data(&mut self, data: &[u8]);
    /// Wartet `ms` Millisekunden.
    fn delay_ms(&mut self, ms: u32);
    /// Monotone Zeit in ms.
    fn now_ms(&mut self) -> u64;
}

/// Fehler des Treibers. Nach jedem Fehler ist das Panel stromlos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// BUSY meldete länger als [`BUSY_TIMEOUT_MS`] beschäftigt.
    BusyTimeout,
    /// Nicht in der Positivliste des Treibers; gesendet wurde nichts.
    NotAllowed(u8),
    /// BUSY reagierte nicht auf den Start des Refreshs (nur [`bw`]).
    NoPanel,
    /// Das Bild hat nicht die zum Modus passende Länge.
    BadFrame,
    /// Die Temperatur liegt außerhalb von [`OPERATING_TEMP_CENTI`]; gesendet wurde nichts.
    OutOfTemperature,
}

/// Teilfenster in Pixeln, Grenzen einschließlich, Ursprung oben links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    /// Erste Spalte (HRST).
    pub x0: u8,
    /// Letzte Spalte (HRED).
    pub x1: u8,
    /// Erste Zeile (VRST).
    pub y0: u8,
    /// Letzte Zeile (VRED).
    pub y1: u8,
}

impl Window {
    /// Das ganze Panel (Reset-Werte von PTLW).
    pub const FULL: Window = Window {
        x0: 0,
        x1: 199,
        y0: 0,
        y1: 199,
    };

    fn is_valid(self) -> bool {
        self.x0 <= self.x1
            && self.y0 <= self.y1
            && usize::from(self.x1) < SIZE
            && usize::from(self.y1) < SIZE
    }

    /// Bytes eines Fensterbildes, `None` wenn Rand oder Breite nicht auf 4 Pixel fallen.
    fn data_bytes(self) -> Option<usize> {
        let width = usize::from(self.x1) - usize::from(self.x0) + 1;
        let height = usize::from(self.y1) - usize::from(self.y0) + 1;
        (self.x0.is_multiple_of(4) && width.is_multiple_of(4)).then_some(width / 4 * height)
    }
}

/// Länge der PTLW-Parameter. Das Datenblatt widerspricht sich (S. 12 und 23: 9 Byte,
/// Parameterliste: 5), die Messreihe klärt es am Board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtlwFormat {
    /// HRST, HRED, VRST, VRED, PMODE.
    Five,
    /// Je ein Nullbyte vor jeder Adresse, dann PMODE.
    Nine,
}

/// Was DTM bei einem Teilfenster erwartet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartialData {
    /// Das ganze Bild ([`FRAME_BYTES`]).
    FullFrame,
    /// Nur die Pixel des Fensters, Zeile für Zeile.
    WindowOnly,
}

/// Parameter eines Refreshs mit PTLW (0x83).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partial {
    /// Fenster.
    pub window: Window,
    /// Parameterformat von PTLW.
    pub format: PtlwFormat,
    /// Umfang der Bilddaten.
    pub data: PartialData,
    /// PMODE: `true` = Teilfenster an, `false` = aus (Voll-Refresh mit gesendetem PTLW).
    pub enable: bool,
}

impl Partial {
    /// PTLW-Parameter und deren Anzahl; `None` bei ungültigem Fenster.
    fn ptlw_bytes(self) -> Option<([u8; 9], usize)> {
        let w = self.window;
        if !w.is_valid() {
            return None;
        }
        let pmode = u8::from(self.enable);
        Some(match self.format {
            PtlwFormat::Five => ([w.x0, w.x1, w.y0, w.y1, pmode, 0, 0, 0, 0], 5),
            PtlwFormat::Nine => ([0, w.x0, 0, w.x1, 0, w.y0, 0, w.y1, pmode], 9),
        })
    }

    /// Erwartete Länge der Bilddaten.
    fn frame_bytes(self) -> Option<usize> {
        match self.data {
            PartialData::FullFrame => Some(FRAME_BYTES),
            PartialData::WindowOnly => self.window.data_bytes(),
        }
    }
}

/// Art des Refreshs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Herstellersequenz, Voll-Refresh (rund 20 s).
    Full,
    /// Schneller Modus mit fester Temperatur (rund 12 s), nur bei Raumtemperatur.
    Fast,
    /// Voll-Init, dazu PTLW nach PON (Reihenfolge ist eine Annahme, nicht belegt).
    Partial(Partial),
}

/// Ergebnis eines Refreshs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    /// Zeit von DRF (Befehl gesendet) bis BUSY HIGH in ms.
    pub drf_ms: u32,
    /// BUSY ging nach DRF auf LOW. Sonst ist `drf_ms` ungültig.
    pub busy_fell: bool,
    /// BUSY-Pegel bei abgeschalteter Versorgung, vor dem Einschalten.
    pub busy_unpowered: bool,
    /// BUSY-Pegel unmittelbar nach dem Reset.
    pub busy_after_reset: bool,
    /// Zeit von Reset-Ende bis BUSY HIGH in ms.
    pub reset_busy_ms: u32,
}

/// Treiber für ein Panel hinter einem [`Port`].
pub struct Epd<P: Port> {
    port: P,
    reset_ms: u32,
}

impl<P: Port> Epd<P> {
    /// Neuer Treiber; Reset-Impuls 50 ms LOW wie beim Hersteller.
    pub fn new(port: P) -> Self {
        Self { port, reset_ms: 50 }
    }

    /// Gibt den Port zurück, etwa um Pegel zu lesen.
    pub fn port(&mut self) -> &mut P {
        &mut self.port
    }

    /// Ein Refresh mit Bild `frame` (Panelformat, [`FRAME_BYTES`] Byte).
    ///
    /// Ablauf: Versorgung, Reset, BUSY HIGH, Init je nach `mode`, PON,
    /// DTM, DRF (hier wird gemessen), POF, DSLP, Versorgung aus.
    /// Bei jedem Fehler wird die Versorgung abgeschaltet.
    pub fn refresh(&mut self, mode: Mode, frame: &[u8]) -> Result<Report, Error> {
        let result = self.refresh_inner(mode, frame);
        self.port.set_power(false);
        result
    }

    fn refresh_inner(&mut self, mode: Mode, frame: &[u8]) -> Result<Report, Error> {
        let ptlw = match mode {
            Mode::Partial(partial) => {
                let bytes = partial.ptlw_bytes().ok_or(Error::NotAllowed(0x83))?;
                if partial.frame_bytes() != Some(frame.len()) {
                    return Err(Error::BadFrame);
                }
                Some(bytes)
            }
            _ => {
                if frame.len() != FRAME_BYTES {
                    return Err(Error::BadFrame);
                }
                None
            }
        };
        let busy_unpowered = self.port.busy_high();
        self.port.set_power(true);
        self.port.delay_ms(POWER_SETTLE_MS);
        self.port.set_reset(false);
        self.port.delay_ms(self.reset_ms);
        self.port.set_reset(true);
        self.port.delay_ms(50);
        let busy_after_reset = self.port.busy_high();
        let t_reset = self.port.now_ms();
        self.wait_busy(0)?;
        let reset_busy_ms = elapsed_ms(t_reset, self.port.now_ms());

        self.send(0xE9, &[0x01])?;
        if mode == Mode::Fast {
            self.send(0xEF, &[0x01])?;
            self.send(0xF6, &[0x24])?;
            self.send(0xEF, &[0x00])?;
            self.send(0xE0, &[0x02])?;
            self.send(0xE6, &[0x5C])?;
            self.send(0xA5, &[])?;
        }
        self.send(0x04, &[])?;
        if let Some((bytes, len)) = ptlw {
            // Parameter sind oben gegen Fenstergrenzen geprüft, 0x83 kein OTP/MTP.
            self.port.command(0x83);
            self.port.data(&bytes[..len]);
        }
        self.send_frame(frame);

        self.send_nowait(0x12, &[0x00])?;
        let t0 = self.port.now_ms();
        let busy_fell = self.wait_busy_from(t0, DRF_FALL_MS)?;
        let drf_ms = elapsed_ms(t0, self.port.now_ms());

        self.send(0x02, &[0x00])?;
        self.send(0x07, &[0xA5])?;
        Ok(Report {
            drf_ms,
            busy_fell,
            busy_unpowered,
            busy_after_reset,
            reset_busy_ms,
        })
    }

    /// Prüft gegen [`ALLOWED`], sendet und wartet auf BUSY.
    fn send(&mut self, cmd: u8, data: &[u8]) -> Result<(), Error> {
        self.send_nowait(cmd, data)?;
        // DSLP: Der Chip schläft, BUSY ist danach ohne Aussage.
        if cmd != 0x07 {
            self.wait_busy(BUSY_FALL_MS)?;
        }
        Ok(())
    }

    fn send_nowait(&mut self, cmd: u8, data: &[u8]) -> Result<(), Error> {
        if !ALLOWED.iter().any(|&(c, d)| c == cmd && d == data) {
            return Err(Error::NotAllowed(cmd));
        }
        self.port.command(cmd);
        if !data.is_empty() {
            self.port.data(data);
        }
        Ok(())
    }

    /// DTM 0x10 mit den Bilddaten (Länge vorher geprüft).
    fn send_frame(&mut self, frame: &[u8]) {
        self.port.command(0x10);
        self.port.data(frame);
    }

    fn wait_busy(&mut self, fall_ms: u64) -> Result<bool, Error> {
        let t0 = self.port.now_ms();
        self.wait_busy_from(t0, fall_ms)
    }

    /// Wartet bis zu `fall_ms` auf BUSY LOW, dann auf BUSY HIGH. Liefert, ob
    /// BUSY gefallen ist. Die Frist von [`BUSY_TIMEOUT_MS`] zählt ab `t0`.
    fn wait_busy_from(&mut self, t0: u64, fall_ms: u64) -> Result<bool, Error> {
        let mut fell = false;
        loop {
            let now = self.port.now_ms();
            if !self.port.busy_high() {
                fell = true;
            } else if fell || now.saturating_sub(t0) >= fall_ms {
                return Ok(fell);
            }
            if now.saturating_sub(t0) >= BUSY_TIMEOUT_MS {
                return Err(Error::BusyTimeout);
            }
            self.port.delay_ms(1);
        }
    }
}

fn elapsed_ms(from: u64, to: u64) -> u32 {
    u32::try_from(to.saturating_sub(from)).unwrap_or(u32::MAX)
}

/// Erwartete Dauer eines schnellen Refreshs in ms (gemessen 12,31 s, `docs/software/pruefprotokolle/display-messung.md`).
pub const FAST_REFRESH_MS: u32 = 12_400;

/// Nach so vielen schnellen Refreshs in Folge kommt ein Voll-Refresh
/// (Auftrag Display, Teil 1, Variante 3).
pub const FAST_BEFORE_FULL: u32 = 5;

/// Temperaturbereich für den schnellen Modus in Hundertstel °C (feste Temperatur im Modus).
pub const FAST_TEMP_CENTI: core::ops::RangeInclusive<i32> = 1500..=3500;

/// Betriebsbereich des Panels in Hundertstel °C (CLAUDE.md).
pub const OPERATING_TEMP_CENTI: core::ops::RangeInclusive<i32> = 0..=4000;

/// Wandelt einen 1-Bit-Puffer (1 = schwarz) ins Panelformat (00 Schwarz, 01 Weiß).
///
/// Die Oberfläche ist für 128 × 296 gezeichnet: Hier erscheint sie waagrecht
/// mittig, senkrecht nur ihr oberer Teil.
///
/// # Panics
///
/// Wenn `out` nicht [`FRAME_BYTES`] lang ist.
pub fn pack_framebuffer(frame: &Framebuffer, out: &mut [u8]) {
    let left = (SIZE - WIDTH as usize) / 2;
    // Gedreht liegt der obere Teil der Oberfläche unten im Puffer.
    let top = if frame.rotate_180() {
        HEIGHT as usize - SIZE
    } else {
        0
    };
    fill_frame(out, |x, y| {
        if x >= left && frame.is_black((x - left) as u32, (y + top) as u32) {
            Color::Black
        } else {
            Color::White
        }
    });
}

/// Das alte G-Panel als [`Display`] der Oberfläche.
///
/// Nur Schwarz und Weiß. Das Panel kann kein schnelles Teilfenster
/// (0x83 braucht 20,5 s, `docs/software/pruefprotokolle/display-messung.md`), deshalb zeigt `show` immer
/// das ganze Bild: der erste Refresh voll, danach bis zu [`FAST_BEFORE_FULL`]
/// schnelle, dann wieder ein Voll-Refresh. Der schnelle Modus läuft nur im
/// Bereich [`FAST_TEMP_CENTI`]; ohne bekannte Temperatur wird voll aufgefrischt,
/// außerhalb von [`OPERATING_TEMP_CENTI`] gar nicht.
pub struct GPanel<'a, P: Port> {
    epd: Epd<P>,
    buf: &'a mut [u8],
    fast_in_a_row: u32,
    temp_centi: Option<i32>,
    next_full: bool,
}

impl<'a, P: Port> GPanel<'a, P> {
    /// `buf` ist der Arbeitspuffer, genau [`FRAME_BYTES`] lang (hier liegt er
    /// beim Aufrufer, weil 10 KB nicht auf den Stapel des Haupttasks passen).
    ///
    /// # Panics
    ///
    /// Wenn `buf` nicht [`FRAME_BYTES`] lang ist.
    pub fn new(epd: Epd<P>, buf: &'a mut [u8]) -> Self {
        assert_eq!(buf.len(), FRAME_BYTES, "Arbeitspuffer hat falsche Größe");
        Self {
            epd,
            buf,
            fast_in_a_row: 0,
            temp_centi: None,
            next_full: true,
        }
    }

    /// Letzte gemessene Temperatur in Hundertstel °C.
    pub fn set_temperature(&mut self, temp_centi: Option<i32>) {
        self.temp_centi = temp_centi;
    }

    /// Zugriff auf den Treiber, etwa für Pegelabfragen.
    pub fn epd(&mut self) -> &mut Epd<P> {
        &mut self.epd
    }
}

impl<P: Port> Display for GPanel<'_, P> {
    type Error = Error;

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            refresh_ms: FAST_REFRESH_MS,
            partial_refresh_ms: None,
        }
    }

    fn show(&mut self, frame: &Framebuffer, _area: Option<Area>) -> Result<(), Error> {
        if let Some(t) = self.temp_centi
            && !OPERATING_TEMP_CENTI.contains(&t)
        {
            return Err(Error::OutOfTemperature);
        }
        let fast_ok = self
            .temp_centi
            .is_some_and(|t| FAST_TEMP_CENTI.contains(&t));
        let mode = if self.next_full || !fast_ok {
            Mode::Full
        } else {
            Mode::Fast
        };
        pack_framebuffer(frame, self.buf);
        self.epd.refresh(mode, self.buf)?;
        if mode == Mode::Fast {
            self.fast_in_a_row += 1;
        } else {
            self.fast_in_a_row = 0;
        }
        self.next_full = self.fast_in_a_row >= FAST_BEFORE_FULL;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec::Vec;

    use cerebro_core::ui::framebuffer::BYTES;

    use super::*;

    #[derive(Debug, PartialEq, Eq, Clone)]
    enum Ev {
        Power(bool),
        Reset(bool),
        Cmd(u8),
        Data(usize, Vec<u8>),
    }

    /// Simuliertes Panel: BUSY ist LOW für `busy_ms` nach jedem Befehl 0x04,
    /// 0x12, 0x02, 0xA5 (und nach dem Reset); `stuck` hält BUSY dauerhaft LOW.
    struct Mock {
        events: Vec<Ev>,
        now: u64,
        busy_until: u64,
        stuck: bool,
        drf_ms: u64,
    }

    impl Mock {
        fn new() -> Self {
            Self {
                events: Vec::new(),
                now: 1000,
                busy_until: 0,
                stuck: false,
                drf_ms: 20_000,
            }
        }
        fn cmds(&self) -> Vec<u8> {
            self.events
                .iter()
                .filter_map(|e| if let Ev::Cmd(c) = e { Some(*c) } else { None })
                .collect()
        }
    }

    impl Port for Mock {
        fn set_power(&mut self, on: bool) {
            self.events.push(Ev::Power(on));
        }
        fn set_reset(&mut self, high: bool) {
            self.events.push(Ev::Reset(high));
            if high {
                self.busy_until = self.now + 5;
            }
        }
        fn busy_high(&mut self) -> bool {
            !self.stuck && self.now >= self.busy_until
        }
        fn command(&mut self, cmd: u8) {
            self.events.push(Ev::Cmd(cmd));
            let busy = match cmd {
                0x12 => self.drf_ms,
                0x04 | 0x02 | 0xA5 => 30,
                _ => 0,
            };
            if busy > 0 {
                self.busy_until = self.now + busy;
            }
        }
        fn data(&mut self, data: &[u8]) {
            let head = data.iter().copied().take(16).collect();
            self.events.push(Ev::Data(data.len(), head));
        }
        fn delay_ms(&mut self, ms: u32) {
            self.now += u64::from(ms);
        }
        fn now_ms(&mut self) -> u64 {
            self.now
        }
    }

    fn frame() -> Vec<u8> {
        std::vec![0x55; FRAME_BYTES]
    }

    #[test]
    fn full_refresh_follows_manufacturer_sequence() {
        let mut epd = Epd::new(Mock::new());
        let report = epd.refresh(Mode::Full, &frame()).unwrap();
        assert_eq!(epd.port().cmds(), [0xE9, 0x04, 0x10, 0x12, 0x02, 0x07]);
        assert!(report.busy_fell);
        assert!(
            (20_000..20_010).contains(&report.drf_ms),
            "{}",
            report.drf_ms
        );
        // Versorgung: erst an, am Ende aus.
        let ev = &epd.port().events;
        assert_eq!(ev.first(), Some(&Ev::Power(true)));
        assert_eq!(ev.last(), Some(&Ev::Power(false)));
        // DTM schickt das ganze Bild in einem Datenblock.
        assert!(ev.contains(&Ev::Data(FRAME_BYTES, std::vec![0x55; 16])));
    }

    #[test]
    fn fast_refresh_follows_manufacturer_sequence() {
        let mut epd = Epd::new(Mock::new());
        epd.refresh(Mode::Fast, &frame()).unwrap();
        assert_eq!(
            epd.port().cmds(),
            [
                0xE9, 0xEF, 0xF6, 0xEF, 0xE0, 0xE6, 0xA5, 0x04, 0x10, 0x12, 0x02, 0x07
            ]
        );
    }

    #[test]
    fn never_sends_otp_mtp_or_psr_commands() {
        for mode in [Mode::Full, Mode::Fast] {
            let mut epd = Epd::new(Mock::new());
            epd.refresh(mode, &frame()).unwrap();
            for bad in [0x00, 0x80, 0x82, 0x90, 0x91, 0xA2, 0x4D] {
                assert!(!epd.port().cmds().contains(&bad), "{bad:#04x} gesendet");
            }
        }
        for &(cmd, _) in ALLOWED {
            assert!(![0x00, 0x10, 0x80, 0x82, 0x90, 0x91, 0x92, 0xA2, 0xA3, 0xA4].contains(&cmd));
        }
    }

    #[test]
    fn rejects_commands_outside_the_whitelist() {
        let mut epd = Epd::new(Mock::new());
        assert_eq!(epd.send(0x91, &[]), Err(Error::NotAllowed(0x91)));
        assert_eq!(epd.send(0x07, &[0x00]), Err(Error::NotAllowed(0x07)));
        assert_eq!(epd.send(0xA5, &[0x00]), Err(Error::NotAllowed(0xA5)));
        assert!(epd.port().events.is_empty(), "nichts darf gesendet werden");
    }

    #[test]
    fn busy_timeout_cuts_power_and_stops_sending() {
        let mut mock = Mock::new();
        mock.stuck = true;
        let mut epd = Epd::new(mock);
        assert_eq!(epd.refresh(Mode::Full, &frame()), Err(Error::BusyTimeout));
        assert!(epd.port().cmds().is_empty(), "nach dem Timeout kein Befehl");
        assert_eq!(epd.port().events.last(), Some(&Ev::Power(false)));
        assert!(epd.port().now >= 1000 + BUSY_TIMEOUT_MS);
    }

    #[test]
    fn drf_without_busy_low_is_flagged() {
        let mut mock = Mock::new();
        mock.drf_ms = 0;
        let mut epd = Epd::new(mock);
        let report = epd.refresh(Mode::Full, &frame()).unwrap();
        assert!(!report.busy_fell);
    }

    #[test]
    fn wrong_frame_size_is_rejected_before_power_on() {
        let mut epd = Epd::new(Mock::new());
        assert_eq!(epd.refresh(Mode::Full, &[0; 10]), Err(Error::BadFrame));
        assert_eq!(epd.port().events, [Ev::Power(false)]);
    }

    fn partial(format: PtlwFormat, data: PartialData, enable: bool) -> Mode {
        let window = Window {
            x0: 0,
            x1: 199,
            y0: 88,
            y1: 111,
        };
        Mode::Partial(Partial {
            window,
            format,
            data,
            enable,
        })
    }

    #[test]
    fn partial_nine_byte_window_is_sent_after_pon() {
        let mut epd = Epd::new(Mock::new());
        let mode = partial(PtlwFormat::Nine, PartialData::WindowOnly, true);
        epd.refresh(mode, &std::vec![0; 1200]).unwrap();
        assert_eq!(
            epd.port().cmds(),
            [0xE9, 0x04, 0x83, 0x10, 0x12, 0x02, 0x07]
        );
        let ptlw = Ev::Data(9, std::vec![0, 0, 0, 199, 0, 88, 0, 111, 1]);
        assert!(epd.port().events.contains(&ptlw));
        assert!(
            epd.port()
                .events
                .contains(&Ev::Data(1200, std::vec![0; 16]))
        );
    }

    #[test]
    fn partial_five_byte_window_and_pmode_off() {
        let mut epd = Epd::new(Mock::new());
        let mode = partial(PtlwFormat::Five, PartialData::FullFrame, false);
        epd.refresh(mode, &frame()).unwrap();
        assert!(
            epd.port()
                .events
                .contains(&Ev::Data(5, std::vec![0, 199, 88, 111, 0]))
        );
    }

    #[test]
    fn partial_rejects_bad_window_and_wrong_length() {
        let mut epd = Epd::new(Mock::new());
        let bad = Window {
            x0: 0,
            x1: 200,
            y0: 0,
            y1: 10,
        };
        let mode = Mode::Partial(Partial {
            window: bad,
            format: PtlwFormat::Nine,
            data: PartialData::FullFrame,
            enable: true,
        });
        assert_eq!(epd.refresh(mode, &frame()), Err(Error::NotAllowed(0x83)));
        let mode = partial(PtlwFormat::Nine, PartialData::WindowOnly, true);
        assert_eq!(epd.refresh(mode, &frame()), Err(Error::BadFrame));
        assert!(epd.port().cmds().is_empty(), "vor der Prüfung kein Befehl");
    }

    /// Testbild: Streifenmuster 0xAA (abwechselnd schwarz und weiß), Pixel (0,0) schwarz.
    fn drawn_frame() -> Framebuffer {
        let mut pbm = std::format!("P4\n{WIDTH} {HEIGHT}\n").into_bytes();
        pbm.extend(core::iter::repeat_n(0xAA, BYTES));
        Framebuffer::from_pbm(&pbm, false).unwrap()
    }

    #[test]
    fn pack_framebuffer_shows_the_centered_upper_part() {
        let mut out = std::vec![0u8; FRAME_BYTES];
        let code = |out: &[u8], x: usize, y: usize| {
            out[y * (SIZE / 4) + x / 4] >> (6 - 2 * (x % 4)) & 0b11
        };
        let fb = drawn_frame();
        pack_framebuffer(&fb, &mut out);
        for y in 0..SIZE {
            for x in 0..SIZE {
                // 128 Spalten ab x 36, links und rechts davon weiß.
                let black = (36..164).contains(&x) && fb.is_black(x as u32 - 36, y as u32);
                assert_eq!(code(&out, x, y), u8::from(!black), "Pixel {x},{y}");
            }
        }
        // Nur das oberste linke Pixel der Oberfläche; gedreht unten rechts.
        let mut pbm = std::format!("P4\n{WIDTH} {HEIGHT}\n").into_bytes();
        pbm.push(0x80);
        pbm.extend(core::iter::repeat_n(0, BYTES - 1));
        pack_framebuffer(&Framebuffer::from_pbm(&pbm, true).unwrap(), &mut out);
        assert_eq!(code(&out, 163, 199), 0);
    }

    fn panel(mock: Mock, buf: &mut [u8]) -> GPanel<'_, Mock> {
        GPanel::new(Epd::new(mock), buf)
    }

    fn modes(p: &mut GPanel<'_, Mock>) -> Vec<bool> {
        // true = schneller Lauf (enthält EF)
        let cmds = p.epd().port().cmds();
        cmds.split(|&c| c == 0xE9)
            .skip(1)
            .map(|run| run.contains(&0xEF))
            .collect()
    }

    #[test]
    fn gpanel_full_then_five_fast_then_full() {
        let mut buf = std::vec![0u8; FRAME_BYTES];
        let mut p = panel(Mock::new(), &mut buf);
        p.set_temperature(Some(2500));
        let fb = drawn_frame();
        for _ in 0..8 {
            p.show(&fb, None).unwrap();
        }
        assert_eq!(
            modes(&mut p),
            [false, true, true, true, true, true, false, true]
        );
    }

    #[test]
    fn gpanel_without_temperature_is_always_full() {
        let mut buf = std::vec![0u8; FRAME_BYTES];
        let mut p = panel(Mock::new(), &mut buf);
        let fb = drawn_frame();
        p.show(&fb, None).unwrap();
        p.show(&fb, None).unwrap();
        assert_eq!(modes(&mut p), [false, false]);
        p.set_temperature(Some(3600)); // über 35 °C: kein schneller Modus
        p.show(&fb, None).unwrap();
        assert_eq!(modes(&mut p), [false, false, false]);
    }

    #[test]
    fn gpanel_refuses_outside_operating_range() {
        let mut buf = std::vec![0u8; FRAME_BYTES];
        let mut p = panel(Mock::new(), &mut buf);
        let fb = drawn_frame();
        for t in [-1, 4001] {
            p.set_temperature(Some(t));
            assert_eq!(p.show(&fb, None), Err(Error::OutOfTemperature));
        }
        assert!(
            p.epd().port().events.is_empty(),
            "nichts gesendet, kein Strom"
        );
    }

    #[test]
    fn gpanel_reports_fast_refresh_time() {
        let mut buf = std::vec![0u8; FRAME_BYTES];
        let p = panel(Mock::new(), &mut buf);
        let caps = p.capabilities();
        assert_eq!(caps.refresh_ms, FAST_REFRESH_MS);
        assert_eq!(caps.partial_refresh_ms, None);
    }

    #[test]
    fn fill_frame_packs_first_pixel_into_high_bits() {
        let mut buf = std::vec![0u8; FRAME_BYTES];
        fill_frame(&mut buf, |x, y| match (x % 4, y) {
            (0, _) => Color::Red,
            (1, _) => Color::Yellow,
            (2, _) => Color::White,
            _ => Color::Black,
        });
        assert_eq!(buf[0], 0b11_10_01_00);
        let mut buf = std::vec![0u8; FRAME_BYTES];
        fill_frame(
            &mut buf,
            |_, y| if y < 100 { Color::Black } else { Color::White },
        );
        assert_eq!(buf[0], 0x00);
        assert_eq!(buf[FRAME_BYTES - 1], 0x55);
    }
}
