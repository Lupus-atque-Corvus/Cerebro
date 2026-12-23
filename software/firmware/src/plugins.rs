//! F7: Plugins aus dem Manifest auf der Karte (`/cerebro/manifest.json`, lädt F5).

use cerebro_core::manifest::{Manifest, ManifestPlugin};
use cerebro_core::ui::data::Plugin;
use log::{info, warn};

use crate::aufnahme::ROOT;
use crate::sd::MOUNT_POINT;

/// Gelesenes Manifest mit `'static`-Daten für Oberfläche und Aufnahme.
#[derive(Clone, Copy)]
pub struct Loaded {
    /// Einträge fürs Menü.
    pub menu: &'static [Plugin<'static>],
    /// Plugins mit Kennung und Grenzen, gleiche Reihenfolge wie `menu`.
    pub plugins: &'static [ManifestPlugin<'static>],
    /// Index des Standard-Plugins.
    pub default: usize,
}

/// Liest das Manifest von der Karte; `None` ohne Datei oder bei Fehlern.
pub fn load() -> Option<Loaded> {
    let path = format!("{MOUNT_POINT}{ROOT}/manifest.json");
    let text = std::fs::read_to_string(&path).ok()?;
    // shortcut: jedes Neuladen behält den alten Text (wenige hundert Byte je Manifest-Änderung);
    // erst nötig zu ändern, wenn das Manifest sehr oft wechselt.
    let text: &'static str = Box::leak(text.into_boxed_str());
    let manifest = Manifest::parse(text)
        .inspect_err(|err| warn!("Manifest ungültig: {err:?}"))
        .ok()?;
    let plugins: &'static [ManifestPlugin<'static>] =
        Box::leak(manifest.plugins().to_vec().into_boxed_slice());
    let menu: &'static [Plugin<'static>] = Box::leak(
        plugins
            .iter()
            .map(|p| Plugin { name: p.name })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    info!(
        "Manifest Version {}: {} Plugins, Standard {}",
        manifest.version,
        plugins.len(),
        plugins.get(manifest.default_index()).map_or("-", |p| p.id)
    );
    Some(Loaded {
        menu,
        plugins,
        default: manifest.default_index(),
    })
}

/// Prüft `json` als Manifest, legt es auf die Karte und liest es neu.
pub fn store(json: &str) -> Option<Loaded> {
    Manifest::parse(json)
        .inspect_err(|err| warn!("Manifest ungültig: {err:?}"))
        .ok()?;
    crate::sd::replace(
        &format!("{MOUNT_POINT}{ROOT}/manifest.json"),
        json.as_bytes(),
    )
    .inspect_err(|err| warn!("Manifest nicht gespeichert: {err}"))
    .ok()?;
    load()
}
