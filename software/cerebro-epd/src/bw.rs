//! Treiber für ein Schwarz/Weiß-Panel mit SSD1681 (1,54 Zoll, 200 × 200), wie es
//! auf dem Waveshare ESP32-S3-ePaper-1.54 (ohne G) sitzt.
//!
//! **Ungetestet am Board.** Es gibt noch kein solches Board; die Befehlsfolgen
//! stammen aus dem Datenblatt „1.54inch e-Paper V2“ (Waveshare, Abschnitte
//! 4.2 und 5) und sind nur gegen einen simulierten Port geprüft. Abgeglichen
//! (nur Werte, kein Code übernommen) mit dem Waveshare-Beispiel für das Board:
//! BUSY HIGH = beschäftigt, 0x01 mit 0xC7 0x00 0x01, 0x11 mit 0x01, Rand 0x01
//! (voll) und 0x80 (teilweise), Anzeige 0xC7 (voll) und 0xCF (teilweise).
//! Waveshare lädt eigene LUTs (0x32); deren Tabellen sind ohne Lizenz und
//! deshalb nicht übernommen, dieser Treiber nutzt die LUTs im OTP des Chips. Vor dem
//! ersten Einsatz am Panel: Controller und Panelmodell am Aufdruck prüfen und
//! `docs/software/display-bw.md` abarbeiten.
//!
//! Sicherheit wie beim G-Panel: Es gehen nur Befehle aus [`ALLOWED_BW`] raus.
//! Die OTP-Befehle dieses Controllers (0x2A VCOM-OTP, 0x30 Waveform-OTP,
//! 0x36 und 0x39) stehen nicht darin. BUSY ist hier HIGH = beschäftigt,
//! umgekehrt wie beim SSD2681.

use cerebro_core::ui::display::{Capabilities, Display};
use cerebro_core::ui::framebuffer::{Area, Framebuffer};

use crate::{BUSY_TIMEOUT_MS, Error, OPERATING_TEMP_CENTI, Port, SIZE};

/// Größe eines Bildes: 1 Bit je Pixel, 1 = Weiß.
pub const BW_FRAME_BYTES: usize = SIZE * SIZE / 8;

/// Dauer eines Voll-Refreshs laut Waveshare (2 s) und eines Teil-Refreshs (0,3 s).
pub const BW_FULL_MS: u32 = 2_000;
/// Dauer eines Teil-Refreshs laut Waveshare.
pub const BW_PARTIAL_MS: u32 = 300;

/// Befehle, die dieser Treiber sendet. Alles andere wird abgewiesen.
pub const ALLOWED_BW: &[u8] = &[
    0x01, // Driver Output Control
    0x10, // Deep Sleep
    0x11, // Data Entry Mode
    0x12, // SW Reset
    0x18, // Temperature Sensor Control
    0x20, // Master Activation
    0x22, // Display Update Control 2
    0x24, // Write RAM (BW)
    0x26, // Write RAM (RED, hier: voriges Bild)
    0x3C, // Border Waveform
    0x44, // RAM X Start/End
    0x45, // RAM Y Start/End
    0x4E, // RAM X Counter
    0x4F, // RAM Y Counter
];

/// Spannung vor dem Reset in ms.
const POWER_SETTLE_MS: u32 = 25;

/// Schwarz/Weiß-Panel als [`Display`]: Voll-Refresh und Teil-Refresh.
///
/// `new` und `old` sind Arbeitspuffer von je [`BW_FRAME_BYTES`] (liegen beim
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
    /// Wenn ein Puffer nicht [`BW_FRAME_BYTES`] lang ist.
    pub fn new(port: P, new: &'a mut [u8], old: &'a mut [u8]) -> Self {
        assert_eq!(new.len(), BW_FRAME_BYTES);
        assert_eq!(old.len(), BW_FRAME_BYTES);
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
        self.send(0x4F, &[0xC7, 0x00])?;
        self.send(cmd, &[])?;
        let data: &[u8] = if from_new { self.new } else { self.old };
        self.port.data(data);
        Ok(())
    }

    /// Reset und Grundeinstellung, `border`: 0x01 voll, 0x80 teilweise.
    fn begin(&mut self, border: u8) -> Result<(), Error> {
        self.port.set_power(true);
        self.port.delay_ms(POWER_SETTLE_MS);
        self.port.set_reset(false);
        self.port.delay_ms(20);
        self.port.set_reset(true);
        self.port.delay_ms(50);
        self.wait_idle()?;
        self.send(0x12, &[])?;
        self.wait_idle()?;
        self.send(0x01, &[0xC7, 0x00, 0x01])?; // 200 Zeilen, Abtastrichtung G199 bis G0 (wie das Waveshare-Beispiel)
        self.send(0x11, &[0x01])?; // Y abwärts, X aufwärts (Datenblatt 4.2)
        self.send(0x44, &[0x00, 0x18])?; // X 0 bis 24 (je 8 Pixel)
        self.send(0x45, &[0xC7, 0x00, 0x00, 0x00])?; // Y 199 bis 0
        self.send(0x3C, &[border])?;
        self.send(0x18, &[0x80]) // interner Temperatursensor
    }

    fn finish(&mut self) -> Result<(), Error> {
        self.wait_idle()?;
        self.send(0x10, &[0x01])?;
        self.port.set_power(false);
        Ok(())
    }

    fn run(&mut self, partial: bool) -> Result<(), Error> {
        self.begin(if partial { 0x80 } else { 0x01 })?;
        // Temperatur und LUT laden: Modus 1 für voll (0xB1), Modus 2 für teilweise (0xB9).
        self.send(0x22, &[if partial { 0xB9 } else { 0xB1 }])?;
        self.send(0x20, &[])?;
        self.wait_idle()?;
        self.write_ram(0x24, true)?;
        // Das RED-RAM hält das vorige Bild (Vergleich beim Teil-Refresh); beim vollen auch das neue.
        self.write_ram(0x26, !partial)?;
        self.send(0x22, &[if partial { 0xCF } else { 0xC7 }])?;
        self.send(0x20, &[])?;
        self.finish()
    }
}

/// Packt `frame` in das Panelformat: 1 Bit je Pixel, MSB links, 1 = Weiß.
pub fn pack_bw(frame: &Framebuffer, out: &mut [u8]) {
    assert_eq!(out.len(), BW_FRAME_BYTES);
    for (y, row) in out.chunks_mut(SIZE / 8).enumerate() {
        for (bx, byte) in row.iter_mut().enumerate() {
            let mut value = 0u8;
            for bit in 0..8 {
                let x = bx * 8 + bit;
                if !frame.is_black(x as u32, y as u32) {
                    value |= 0x80 >> bit;
                }
            }
            *byte = value;
        }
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
        if result.is_err() {
            self.port.set_power(false);
            self.has_old = false;
            return result;
        }
        self.old.copy_from_slice(self.new);
        self.has_old = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec::Vec;

    use super::*;
    use cerebro_core::ui::framebuffer::Rotation;

    #[derive(Debug, PartialEq, Eq, Clone)]
    enum Ev {
        Power(bool),
        Reset(bool),
        Cmd(u8),
        Data(Vec<u8>),
    }

    #[derive(Default)]
    struct Mock {
        events: Vec<Ev>,
        now: u64,
        stuck_busy: bool,
    }

    impl Port for Mock {
        fn set_power(&mut self, on: bool) {
            self.events.push(Ev::Power(on));
        }
        fn set_reset(&mut self, high: bool) {
            self.events.push(Ev::Reset(high));
        }
        fn busy_high(&mut self) -> bool {
            self.stuck_busy
        }
        fn command(&mut self, cmd: u8) {
            self.events.push(Ev::Cmd(cmd));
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

    fn cmds(p: &mut BwPanel<'_, Mock>) -> Vec<u8> {
        p.port()
            .events
            .iter()
            .filter_map(|e| if let Ev::Cmd(c) = e { Some(*c) } else { None })
            .collect()
    }

    fn frame_with_black_corner() -> Framebuffer {
        // PBM P4: 1 = schwarz; nur das Pixel oben links.
        let mut data = std::vec::Vec::from(*b"P4\n200 200\n");
        let mut body = std::vec![0u8; BW_FRAME_BYTES];
        body[0] = 0x80;
        data.extend(body);
        Framebuffer::from_pbm(&data, Rotation::Deg0).unwrap()
    }

    #[test]
    fn all_sent_commands_are_allowed_and_otp_is_not() {
        let (mut n, mut o) = ([0u8; BW_FRAME_BYTES], [0u8; BW_FRAME_BYTES]);
        let mut p = BwPanel::new(Mock::default(), &mut n, &mut o);
        for forbidden in [0x2A, 0x30, 0x36, 0x39, 0x32, 0x38] {
            assert_eq!(p.send(forbidden, &[]), Err(Error::NotAllowed(forbidden)));
        }
        assert!(p.port().events.is_empty());
    }

    #[test]
    fn first_refresh_is_full_and_follows_datasheet() {
        let (mut n, mut o) = ([0u8; BW_FRAME_BYTES], [0u8; BW_FRAME_BYTES]);
        let mut p = BwPanel::new(Mock::default(), &mut n, &mut o);
        p.set_temperature(Some(2500));
        p.show(&Framebuffer::new(Rotation::Deg0), Some(Area::FULL))
            .unwrap();
        assert_eq!(
            cmds(&mut p),
            [
                0x12, 0x01, 0x11, 0x44, 0x45, 0x3C, 0x18, 0x22, 0x20, 0x4E, 0x4F, 0x24, 0x4E, 0x4F,
                0x26, 0x22, 0x20, 0x10
            ]
        );
        let ev = &p.port().events;
        assert_eq!(ev.first(), Some(&Ev::Power(true)));
        assert_eq!(ev.last(), Some(&Ev::Power(false)));
        // Voll: LUT-Modus 1 (0xB1) und Anzeige mit Modus 1 (0xC7), Rand 0x01.
        assert!(ev.contains(&Ev::Data(std::vec![0xB1])));
        assert!(ev.contains(&Ev::Data(std::vec![0xC7])));
        assert!(ev.contains(&Ev::Data(std::vec![0x01])));
        assert_eq!(
            ev.iter()
                .filter(|e| matches!(e, Ev::Data(d) if d.len() == BW_FRAME_BYTES))
                .count(),
            2
        );
    }

    #[test]
    fn second_refresh_with_area_is_partial_with_old_image_in_red_ram() {
        let (mut n, mut o) = ([0u8; BW_FRAME_BYTES], [0u8; BW_FRAME_BYTES]);
        let mut p = BwPanel::new(Mock::default(), &mut n, &mut o);
        p.set_temperature(Some(2500));
        p.show(&Framebuffer::new(Rotation::Deg0), None).unwrap();
        p.port().events.clear();
        p.show(&frame_with_black_corner(), Some(Area::FULL))
            .unwrap();
        let ev = p.port().events.clone();
        assert!(ev.contains(&Ev::Data(std::vec![0xB9])));
        assert!(ev.contains(&Ev::Data(std::vec![0xCF])));
        assert!(ev.contains(&Ev::Data(std::vec![0x80]))); // Rand für Teil-Refresh
        let frames: Vec<&Vec<u8>> = ev
            .iter()
            .filter_map(|e| {
                if let Ev::Data(d) = e
                    && d.len() == BW_FRAME_BYTES
                {
                    Some(d)
                } else {
                    None
                }
            })
            .collect();
        // Erst das neue Bild (schwarzes Pixel oben links = Bit 7 gelöscht), dann das alte (alles weiß).
        assert_eq!(frames[0][0], 0x7F);
        assert!(frames[1].iter().all(|&b| b == 0xFF));
    }

    #[test]
    fn no_temperature_or_out_of_range_sends_nothing() {
        let (mut n, mut o) = ([0u8; BW_FRAME_BYTES], [0u8; BW_FRAME_BYTES]);
        let mut p = BwPanel::new(Mock::default(), &mut n, &mut o);
        assert_eq!(
            p.show(&Framebuffer::new(Rotation::Deg0), None),
            Err(Error::OutOfTemperature)
        );
        p.set_temperature(Some(4500));
        assert_eq!(
            p.show(&Framebuffer::new(Rotation::Deg0), None),
            Err(Error::OutOfTemperature)
        );
        p.set_temperature(Some(-100));
        assert_eq!(
            p.show(&Framebuffer::new(Rotation::Deg0), None),
            Err(Error::OutOfTemperature)
        );
        assert!(p.port().events.is_empty());
    }

    #[test]
    fn busy_timeout_powers_off_and_forgets_old_image() {
        let (mut n, mut o) = ([0u8; BW_FRAME_BYTES], [0u8; BW_FRAME_BYTES]);
        let port = Mock {
            stuck_busy: true,
            ..Mock::default()
        };
        let mut p = BwPanel::new(port, &mut n, &mut o);
        p.set_temperature(Some(2500));
        assert_eq!(
            p.show(&Framebuffer::new(Rotation::Deg0), None),
            Err(Error::BusyTimeout)
        );
        assert_eq!(p.port().events.last(), Some(&Ev::Power(false)));
        assert!(!p.has_old);
    }

    #[test]
    fn capabilities_announce_partial_refresh() {
        let (mut n, mut o) = ([0u8; BW_FRAME_BYTES], [0u8; BW_FRAME_BYTES]);
        let p = BwPanel::new(Mock::default(), &mut n, &mut o);
        assert_eq!(p.capabilities().partial_refresh_ms, Some(300));
        assert_eq!(p.capabilities().refresh_ms, 2_000);
    }
}
