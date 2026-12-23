//! microSD über SDMMC, 1 Bit (CLAUDE.md: kein SPI-Modus), FAT über VFS unter `/sdcard`.

use std::sync::{Mutex, MutexGuard, PoisonError};

use esp_idf_svc::fs::fatfs::Fatfs;
use esp_idf_svc::hal::gpio::{AnyIOPin, Gpio39, Gpio40, Gpio41, Pin};
use esp_idf_svc::hal::sd::mmc::{SDMMC0, SdMmcHostDriver, config::Configuration as HostConfig};
use esp_idf_svc::hal::sd::{SdCardDriver, config::Configuration as CardConfig};
use esp_idf_svc::io::vfs::MountedFatfs;
use esp_idf_svc::sys::EspError;

use crate::{board, expect_pin};

/// Einhängepunkt der Karte.
pub const MOUNT_POINT: &str = "/sdcard";

/// Bild für „Bild aus Datei“: PBM P4, 128 × 296, 1 = schwarz.
pub const IMAGE_PATH: &str = "/sdcard/bild.pbm";

type Card = MountedFatfs<Fatfs<SdCardDriver<SdMmcHostDriver<'static>>>>;

/// Eingehängte Karte; beim Löschen wird ausgehängt.
pub struct Sd {
    _card: Card,
}

/// Schreibt gerade jemand außerhalb der Aufnahme? Das Herunterfahren wartet darauf.
static WRITING: Mutex<()> = Mutex::new(());

/// Für kurze Schreibvorgänge neben der Aufnahme halten; siehe [`crate::energie::power_off`].
pub fn write_lock() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ersetzt eine Datei über `<Pfad>.tmp`, damit eine abgebrochene Schreibung kein halbes Ergebnis
/// hinterlässt, das später als fertig gilt.
///
/// # Errors
///
/// Wenn die Karte nicht schreibbar ist.
pub fn replace(path: &str, data: &[u8]) -> std::io::Result<()> {
    let _writing = write_lock();
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, data)?;
    // FatFS überschreibt beim Umbenennen nicht.
    let _ = std::fs::remove_file(path);
    std::fs::rename(&tmp, path)
}

/// Größe und freier Platz des eingehängten Volumes in Byte (Konsole `karte`).
///
/// Zeigt die Größe der Partition, die FAT gemountet hat, nicht die der Karte.
#[must_use]
pub fn space() -> Option<(u64, u64)> {
    let path = c"/sdcard";
    let (mut total, mut free) = (0u64, 0u64);
    // SAFETY: Pfad ist NUL-terminiert, beide Zeiger zeigen auf lebende u64.
    let ok =
        unsafe { esp_idf_svc::sys::esp_vfs_fat_info(path.as_ptr(), &raw mut total, &raw mut free) }
            == esp_idf_svc::sys::ESP_OK;
    ok.then_some((total, free))
}

/// Ob mindestens `min` Byte frei sind, siehe [`cerebro_core::recording::has_room`].
#[must_use]
pub fn has_room(min: u64) -> bool {
    let free = space().map(|(_, free)| free);
    if free.is_none() {
        log::warn!("Karte: freier Platz nicht lesbar");
    }
    cerebro_core::recording::has_room(free, min)
}

/// Hängt die Karte ein.
///
/// # Errors
///
/// Fehlt die Karte oder ist sie nicht FAT-formatiert, kommt ein Fehler zurück;
/// die Firmware läuft dann ohne Karte weiter.
pub fn mount(
    slot: SDMMC0<'static>,
    clk: Gpio39<'static>,
    d0: Gpio40<'static>,
    cmd: Gpio41<'static>,
) -> Result<Sd, EspError> {
    expect_pin("SD CLK", clk.pin(), board::SD_CLK)?;
    expect_pin("SD D0", d0.pin(), board::SD_D0)?;
    expect_pin("SD CMD", cmd.pin(), board::SD_CMD)?;
    let host = SdMmcHostDriver::new_1bit(
        slot,
        cmd,
        clk,
        d0,
        None::<AnyIOPin>,
        None::<AnyIOPin>,
        &HostConfig::new(),
    )?;
    let driver = SdCardDriver::new_mmc(host, &CardConfig::new())?;
    let fatfs = Fatfs::new_sdcard(0, driver)?;
    Ok(Sd {
        _card: MountedFatfs::mount(fatfs, MOUNT_POINT, 4)?,
    })
}
