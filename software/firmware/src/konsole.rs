//! Virtuelle Tasten über die serielle Konsole (Spezifikation 4, Punkt 3).
//!
//! Liest Zeilen vom USB-Serial-JTAG und gibt sie über einen Kanal ab. Die
//! Auswertung (`hoch`, `rec lang`, ...) liegt in `cerebro_core::ui::gestures`.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use esp_idf_svc::sys::{self, EspError};
use log::{error, warn};

/// Längste Zeile; längere werden verworfen.
const MAX_LINE: usize = 256;

/// Startet den Lese-Thread und liefert den Kanal mit den Zeilen.
///
/// # Errors
///
/// Wenn der Thread nicht startet.
pub fn start() -> Result<Receiver<String>, EspError> {
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("konsole".into())
        .stack_size(8192)
        .spawn(move || {
            let mut line = Vec::with_capacity(MAX_LINE);
            // Nach einer zu langen Zeile alles bis zum Zeilenende verwerfen, sonst liefe der Rest als Befehl.
            let mut skipping = false;
            let mut byte = 0u8;
            loop {
                // Die Standardkonsole liest ohne Treiber nicht blockierend: 0 oder -1 heißt „nichts da“.
                // Bewusst kein USB-Serial-JTAG-Treiber: Er würde auch die Log-Ausgabe übernehmen und
                // ohne angeschlossenen Host blockieren können (Akkubetrieb).
                // SAFETY: Schreibt höchstens 1 Byte in `byte`.
                let n = unsafe { sys::read(0, (&raw mut byte).cast(), 1) };
                if n <= 0 {
                    std::thread::sleep(Duration::from_millis(20));
                    continue;
                }
                match byte {
                    b'\n' | b'\r' => {
                        if skipping {
                            skipping = false;
                        } else if !line.is_empty() {
                            let text = String::from_utf8_lossy(&line).into_owned();
                            line.clear();
                            if tx.send(text).is_err() {
                                error!("Konsole: Empfänger weg, Thread endet");
                                return;
                            }
                        }
                    }
                    b if line.len() < MAX_LINE => line.push(b),
                    _ => {
                        warn!("Konsole: Zeile zu lang, verworfen");
                        line.clear();
                        skipping = true;
                    }
                }
            }
        })
        .map_err(|_| EspError::from_infallible::<{ sys::ESP_FAIL }>())?;
    Ok(rx)
}
