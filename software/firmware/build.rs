// Gibt die von esp-idf-sys ermittelten Build-Einstellungen (Linker-Argumente,
// cfg-Flags) an rustc weiter.
// Nach der Vorlage esp-rs/esp-idf-template (Apache-2.0), siehe NOTICE.md.
fn main() {
    embuild::espidf::sysenv::output();
    // Bauzeitpunkt (Unix-Sekunden, UTC) als Startwert der Uhr, siehe `uhr.rs`.
    // Eine nie vorhandene Datei erzwingt, dass das Skript bei jedem Build läuft.
    println!("cargo:rerun-if-changed=nicht-vorhanden-immer-neu-bauen");
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    println!("cargo:rustc-env=CEREBRO_BUILD_UNIX={unix}");
}
