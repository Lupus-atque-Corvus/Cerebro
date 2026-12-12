// Gibt die von esp-idf-sys ermittelten Build-Einstellungen (Linker-Argumente,
// cfg-Flags) an rustc weiter.
// Nach der Vorlage esp-rs/esp-idf-template (Apache-2.0), siehe NOTICE.md.
fn main() {
    embuild::espidf::sysenv::output();
}
