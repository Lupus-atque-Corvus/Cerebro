//! Treiber für das Schwarz/Weiß-Panel Good Display GDEY029T94 (2,9 Zoll,
//! 128 × 296 hochkant) mit Controller SSD1680.
//!
//! Am Panel geprüft am 24.12.2026 (`docs/software/pruefprotokolle/panel-gdey029t94.md`). Werte aus
//! den Datenblättern GDEY029T94 (S. 9, 10, 14 bis 24, 31) und SSD1680 Rev 0.14
//! (S. 20 bis 33), abgeglichen mit dem Beispiel von Good Display für dieses
//! Panel (nur Werte, kein Code übernommen). Herleitung und Checkliste für den
//! ersten Einsatz: `docs/software/display-gdey029t94.md`.
//!
//! Sicherheit: Es gehen nur Befehle aus [`ALLOWED_BW`] raus. Die OTP-Befehle
//! (0x08 Initial Code, 0x2A VCOM, 0x30 Waveform, 0x36 OTP-Auswahl, 0x39
//! OTP-Modus) und das Laden einer eigenen LUT (0x32) stehen nicht darin; die
//! Waveform kommt ab Werk aus dem OTP. Gelesen wird nicht (das ginge nur bis
//! 2,5 MHz). BUSY ist HIGH = beschäftigt, umgekehrt wie beim SSD2681.

use cerebro_core::ui::display::{Capabilities, Display};
use cerebro_core::ui::framebuffer::{Area, BYTES, Framebuffer, HEIGHT, ROW_BYTES};

use crate::{BUSY_TIMEOUT_MS, Error, OPERATING_TEMP_CENTI, Port};

/// Dauer eines Voll-Refreshs bei 25 °C (Datenblatt S. 10).
pub const BW_FULL_MS: u32 = 3_000;
/// Dauer eines Teil-Refreshs bei 25 °C (Datenblatt S. 10).
pub const BW_PARTIAL_MS: u32 = 300;

/// Letzte Spalte (je 8 Pixel) und letzte Zeile im RAM.
const LAST_COLUMN: u8 = (ROW_BYTES - 1) as u8;
const LAST_ROW: [u8; 2] = (HEIGHT as u16 - 1).to_le_bytes();

/// Befehle, die dieser Treiber sendet. Alles andere wird abgewiesen.
pub const ALLOWED_BW: &[u8] = &[
    0x01, // Driver Output Control
    0x10, // Deep Sleep
    0x11, // Data Entry Mode
    0x12, // SW Reset
    0x18, // Temperature Sensor Control
    0x20, // Master Activation
    0x21, // Display Update Control 1
    0x22, // Display Update Control 2
    0x24, // Write RAM (BW)
    0x26, // Write RAM (RED, hier: voriges Bild)
    0x3C, // Border Waveform
    0x44, // RAM X Start/End
    0x45, // RAM Y Start/End
    0x4E, // RAM X Counter
    0x4F, // RAM Y Counter
];

/// Versorgung vor dem Reset in ms (Datenblatt S. 31: mindestens 10).
const POWER_SETTLE_MS: u32 = 25;
/// So lange nach dem Start eines Refreshs muss BUSY HIGH sein.
const BUSY_RISE_MS: u32 = 10;

/// Schwarz/Weiß-Panel als [`Display`]: Voll-Refresh und Teil-Refresh.
///
/// `new` und `old` sind Arbeitspuffer von je [`BYTES`] (liegen beim
/// Aufrufer, wie beim G-Panel). Der Teil-Refresh braucht das vorige Bild; nach
/// dem Start gibt es keins, dann ist der erste Refresh voll.
pub struct BwPanel<'a, P: Port> {
    port: P,
    new: &'a mut [u8],
    old: &'a mut [u8],
    has_old: bool,
    temp_centi: Option<i32>,
}

impl<'a, P: Port> BwPanel<'a, P> {
    /// # Panics
    ///
    /// Wenn ein Puffer nicht [`BYTES`] lang ist.
    pub fn new(port: P, new: &'a mut [u8], old: &'a mut [u8]) -> Self {
        assert_eq!(new.len(), BYTES);
        assert_eq!(old.len(), BYTES);
        Self {
            port,
            new,
            old,
            has_old: false,
            temp_centi: None,
        }
    }

    /// Temperatur in 1/100 °C (SHTC3) für die Betriebsgrenzen; `None` = unbekannt.
    pub fn set_temperature(&mut self, temp_centi: Option<i32>) {
        self.temp_centi = temp_centi;
    }

    /// Zugriff auf den Port (Tests, Diagnose).
    pub fn port(&mut self) -> &mut P {
        &mut self.port
    }

    fn send(&mut self, cmd: u8, data: &[u8]) -> Result<(), Error> {
        if !ALLOWED_BW.contains(&cmd) {
            return Err(Error::NotAllowed(cmd));
        }
        self.port.command(cmd);
        if !data.is_empty() {
            self.port.data(data);
        }
        Ok(())
    }

    /// BUSY ist HIGH, solange der Controller arbeitet.
    fn wait_idle(&mut self) -> Result<(), Error> {
        let t0 = self.port.now_ms();
        while self.port.busy_high() {
            if self.port.now_ms().saturating_sub(t0) >= BUSY_TIMEOUT_MS {
                return Err(Error::BusyTimeout);
            }
            self.port.delay_ms(1);
        }
        Ok(())
    }

    fn write_ram(&mut self, cmd: u8, from_new: bool) -> Result<(), Error> {
        self.send(0x4E, &[0x00])?;
        self.send(0x4F, &[0x00, 0x00])?;
        self.send(cmd, &[])?;
        let data: &[u8] = if from_new { self.new } else { self.old };
        self.port.data(data);
        Ok(())
    }

    /// Reset und Grundeinstellung, `border`: 0x05 voll, 0x80 teilweise.
    fn begin(&mut self, border: u8) -> Result<(), Error> {
        self.port.set_power(true);
        self.port.delay_ms(POWER_SETTLE_MS);
        self.port.set_reset(false);
        self.port.delay_ms(10);
        self.port.set_reset(true);
        self.port.delay_ms(10);
        self.wait_idle()?;
        self.send(0x12, &[])?;
        self.port.delay_ms(10);
        self.wait_idle()?;
        self.send(0x01, &[LAST_ROW[0], LAST_ROW[1], 0x00])?;
        self.send(0x11, &[0x03])?; // X und Y aufwärts, zeilenweise wie der Framebuffer
        self.send(0x44, &[0x00, LAST_COLUMN])?;
        self.send(0x45, &[0x00, 0x00, LAST_ROW[0], LAST_ROW[1]])?;
        self.send(0x3C, &[border])?;
        // Quellen S8 bis S167: Damit beginnt das Panel bei RAM-Spalte 0, X-Versatz 0.
        self.send(0x21, &[0x00, 0x80])?;
        self.send(0x18, &[0x80]) // interner Temperatursensor
    }

    fn run(&mut self, partial: bool) -> Result<(), Error> {
        self.begin(if partial { 0x80 } else { 0x05 })?;
        self.write_ram(0x24, true)?;
        // Das RED-RAM hält das vorige Bild (Vergleich beim Teil-Refresh); beim vollen auch das neue.
        self.write_ram(0x26, !partial)?;
        // Temperatur und Werks-LUT laden, anzeigen, Analogteil aus: Modus 1 voll, Modus 2 teilweise.
        self.send(0x22, &[if partial { 0xFF } else { 0xF7 }])?;
        self.send(0x20, &[])?;
        self.port.delay_ms(BUSY_RISE_MS);
        if !self.port.busy_high() {
            // Der Pull-down an BUSY meldet ein fehlendes Panel sonst als fertig.
            return Err(Error::NoPanel);
        }
        self.wait_idle()?;
        self.send(0x10, &[0x01])
    }
}

/// Packt `frame` in das Panelformat: 1 = Weiß, um 180° gedreht. Zeile 0 des Panels liegt
/// gegenüber der Flexleitung, im Gerät liegt die Flexleitung oben (am Panel bestätigt).
fn pack_bw(frame: &Framebuffer, out: &mut [u8]) {
    for (out, byte) in out.iter_mut().zip(frame.as_bytes().iter().rev()) {
        *out = !byte.reverse_bits();
    }
}

impl<P: Port> Display for BwPanel<'_, P> {
    type Error = Error;

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            refresh_ms: BW_FULL_MS,
            partial_refresh_ms: Some(BW_PARTIAL_MS),
        }
    }

    fn show(&mut self, frame: &Framebuffer, area: Option<Area>) -> Result<(), Error> {
        let Some(temp) = self.temp_centi else {
            // Ohne Temperatur nichts riskieren: die Betriebsgrenzen sind nicht prüfbar.
            return Err(Error::OutOfTemperature);
        };
        if !OPERATING_TEMP_CENTI.contains(&temp) {
            return Err(Error::OutOfTemperature);
        }
        pack_bw(frame, self.new);
        // Teil-Refresh nur mit vorigem Bild. Das Teilfenster ist immer das ganze Bild:
        // 0,3 s sind schnell genug, und der Controller vergleicht ohnehin pixelweise.
        let partial = area.is_some() && self.has_old;
        let result = self.run(partial);
        self.port.set_power(false);
        self.has_old = result.is_ok();
        self.old.copy_from_slice(self.new);
        result
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec::Vec;

    use cerebro_core::ui::display::{Plan, RefreshPlanner};
    use cerebro_core::ui::framebuffer::WIDTH;

    use super::*;

    #[derive(Debug, PartialEq, Eq, Clone)]
    enum Ev {
        Power(bool),
        Reset(bool),
        Cmd(u8),
        Data(Vec<u8>),
    }

    /// Simuliertes Panel: BUSY ist HIGH für `refresh_ms` nach 0x20.
    struct Mock {
        events: Vec<Ev>,
        now: u64,
        busy_until: u64,
        refresh_ms: u64,
    }

    impl Mock {
        fn new(refresh_ms: u64) -> Self {
            Self {
                events: Vec::new(),
                now: 0,
                busy_until: 0,
                refresh_ms,
            }
        }
    }

    impl Port for Mock {
        fn set_power(&mut self, on: bool) {
            self.events.push(Ev::Power(on));
        }
        fn set_reset(&mut self, high: bool) {
            self.events.push(Ev::Reset(high));
        }
        fn busy_high(&mut self) -> bool {
            self.now < self.busy_until
        }
        fn command(&mut self, cmd: u8) {
            assert!(!self.busy_high(), "{cmd:#04x} während BUSY");
            self.events.push(Ev::Cmd(cmd));
            if cmd == 0x20 {
                self.busy_until = self.now + self.refresh_ms;
            }
        }
        fn data(&mut self, data: &[u8]) {
            self.events.push(Ev::Data(data.to_vec()));
        }
        fn delay_ms(&mut self, ms: u32) {
            self.now += u64::from(ms);
        }
        fn now_ms(&mut self) -> u64 {
            self.now
        }
    }

    /// Führt `f` mit einem frischen Panel aus.
    fn with_panel(refresh_ms: u64, f: impl FnOnce(&mut BwPanel<'_, Mock>)) {
        let (mut n, mut o) = ([0u8; BYTES], [0u8; BYTES]);
        let mut p = BwPanel::new(Mock::new(refresh_ms), &mut n, &mut o);
        p.set_temperature(Some(2500));
        f(&mut p);
    }

    /// Gesendete Befehle mit ihren Daten; Bilddaten auf das erste Byte gekürzt.
    fn sent(p: &mut BwPanel<'_, Mock>) -> Vec<(u8, Vec<u8>)> {
        let mut out: Vec<(u8, Vec<u8>)> = Vec::new();
        for ev in &p.port().events {
            match ev {
                Ev::Cmd(cmd) => out.push((*cmd, Vec::new())),
                Ev::Data(d) if d.len() == BYTES => out.last_mut().unwrap().1.push(d[BYTES - 1]),
                Ev::Data(d) => out.last_mut().unwrap().1.extend(d),
                Ev::Power(_) | Ev::Reset(_) => {}
            }
        }
        out
    }

    fn frame_with_black_corner() -> Framebuffer {
        // PBM P4: 1 = schwarz; nur das Pixel oben links.
        let mut data = std::format!("P4\n{WIDTH} {HEIGHT}\n").into_bytes();
        let mut body = std::vec![0u8; BYTES];
        body[0] = 0x80;
        data.extend(body);
        Framebuffer::from_pbm(&data, false).unwrap()
    }

    #[test]
    fn otp_and_lut_commands_are_blocked() {
        with_panel(3000, |p| {
            for forbidden in [0x08, 0x09, 0x2A, 0x30, 0x32, 0x36, 0x38, 0x39] {
                assert!(!ALLOWED_BW.contains(&forbidden), "{forbidden:#04x}");
                assert_eq!(p.send(forbidden, &[]), Err(Error::NotAllowed(forbidden)));
            }
            assert!(p.port().events.is_empty());
        });
    }

    #[test]
    fn first_refresh_is_full_and_follows_datasheet() {
        with_panel(3000, |p| {
            p.show(&frame_with_black_corner(), Some(Area::FULL))
                .unwrap();
            let expected: &[(u8, &[u8])] = &[
                (0x12, &[]),
                (0x01, &[0x27, 0x01, 0x00]), // 296 Zeilen
                (0x11, &[0x03]),
                (0x44, &[0x00, 0x0F]), // 16 Spalten zu 8 Pixeln
                (0x45, &[0x00, 0x00, 0x27, 0x01]),
                (0x3C, &[0x05]),
                (0x21, &[0x00, 0x80]),
                (0x18, &[0x80]),
                (0x4E, &[0x00]),
                (0x4F, &[0x00, 0x00]),
                (0x24, &[0xFE]), // schwarzes Pixel oben links = letztes Bit im RAM gelöscht
                (0x4E, &[0x00]),
                (0x4F, &[0x00, 0x00]),
                (0x26, &[0xFE]),
                (0x22, &[0xF7]),
                (0x20, &[]),
                (0x10, &[0x01]),
            ];
            let sent = sent(p);
            let sent: Vec<(u8, &[u8])> = sent.iter().map(|(c, d)| (*c, d.as_slice())).collect();
            assert_eq!(sent, expected);
            let ev = &p.port().events;
            assert_eq!(ev.first(), Some(&Ev::Power(true)));
            assert_eq!(ev.last(), Some(&Ev::Power(false)));
            assert!(p.port().now >= 3000, "wartet das Ende des Refreshs ab");
        });
    }

    #[test]
    fn second_refresh_with_area_is_partial_with_old_image_in_red_ram() {
        with_panel(300, |p| {
            p.show(&Framebuffer::new(false), None).unwrap();
            p.port().events.clear();
            p.show(&frame_with_black_corner(), Some(Area::FULL))
                .unwrap();
            let sent = sent(p);
            for want in [
                (0x3C, std::vec![0x80]), // Rand unverändert
                (0x24, std::vec![0xFE]), // neues Bild
                (0x26, std::vec![0xFF]), // altes Bild, ganz weiß
                (0x22, std::vec![0xFF]), // Modus 2
            ] {
                assert!(sent.contains(&want), "{want:02x?} fehlt");
            }
        });
    }

    #[test]
    fn no_temperature_or_out_of_range_sends_nothing() {
        with_panel(3000, |p| {
            for temp in [None, Some(4001), Some(-1)] {
                p.set_temperature(temp);
                assert_eq!(
                    p.show(&Framebuffer::new(false), None),
                    Err(Error::OutOfTemperature)
                );
            }
            assert!(p.port().events.is_empty());
        });
    }

    #[test]
    fn busy_timeout_powers_off_and_forgets_old_image() {
        with_panel(300, |p| {
            p.show(&Framebuffer::new(false), None).unwrap();
            p.port().refresh_ms = u64::MAX / 2;
            assert_eq!(
                p.show(&Framebuffer::new(false), Some(Area::FULL)),
                Err(Error::BusyTimeout)
            );
            assert_eq!(p.port().events.last(), Some(&Ev::Power(false)));
            assert!(!p.has_old, "der nächste Refresh ist voll");
        });
    }

    #[test]
    fn old_panel_or_missing_panel_is_an_error() {
        // SSD2681: BUSY ist im Leerlauf HIGH. Der Treiber wartet und sendet keinen Befehl.
        with_panel(300, |p| {
            p.port().busy_until = u64::MAX;
            assert_eq!(
                p.show(&Framebuffer::new(false), None),
                Err(Error::BusyTimeout)
            );
            assert!(sent(p).is_empty());
        });
        // Kein Panel: BUSY bleibt durch den Pull-down LOW.
        with_panel(0, |p| {
            assert_eq!(p.show(&Framebuffer::new(false), None), Err(Error::NoPanel));
            assert_eq!(p.port().events.last(), Some(&Ev::Power(false)));
            assert!(!p.has_old);
        });
    }

    #[test]
    fn planner_forces_a_full_refresh_after_five_partial_ones() {
        with_panel(300, |p| {
            let mut planner = RefreshPlanner::new(0);
            let modes: Vec<bool> = (0..8)
                .map(|i| {
                    let frame = if i % 2 == 0 {
                        Framebuffer::new(false)
                    } else {
                        frame_with_black_corner()
                    };
                    let plan = planner.plan(&frame, i, true, p.capabilities());
                    let area = match plan {
                        Plan::Partial(area) => Some(area),
                        _ => None,
                    };
                    p.port().events.clear();
                    p.show(&frame, area).unwrap();
                    planner.mark_shown(&frame, plan, i);
                    sent(p).contains(&(0x22, std::vec![0xF7]))
                })
                .collect();
            assert_eq!(
                modes,
                [true, false, false, false, false, false, true, false]
            );
        });
    }
}
