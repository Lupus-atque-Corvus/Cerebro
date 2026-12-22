//! Schreibt alle Bildschirme der Oberfläche als PNG nach `docs/software/ui/`
//! und dazu eine Übersicht `README.md`.
//!
//! Aufruf aus `software/`: `cargo run -p cerebro-ui-preview`
//! Optional ein anderes Zielverzeichnis als erstes Argument.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use cerebro_core::ui::framebuffer::{HEIGHT, WIDTH};
use cerebro_ui_preview::{render, scenes, write_png};

/// Vergrößerung der PNGs, damit Details auf dem Bildschirm erkennbar sind.
const SCALE: u32 = 2;

fn main() -> ExitCode {
    let out_dir = std::env::args_os().nth(1).map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../docs/software/ui"),
        PathBuf::from,
    );
    if let Err(err) = std::fs::create_dir_all(&out_dir) {
        eprintln!("Verzeichnis {} nicht anlegbar: {err}", out_dir.display());
        return ExitCode::FAILURE;
    }

    let mut index = format!(
        "# Oberfläche: Vorschau\n\n\
         Erzeugt mit `cargo run -p cerebro-ui-preview` (in `software/`). Nicht von Hand bearbeiten.\n\n\
         Jedes Bild zeigt das Panel ({WIDTH} × {HEIGHT} Pixel, hochkant) zweifach vergrößert, nur Schwarz und Weiß. \
         Gestaltung: Entwurf 1 „Etikett auf Perforation“. \
         Die Beispieldaten stehen in `software/tools/ui-vorschau/src/lib.rs`.\n\n",
    );
    for scene in scenes() {
        let fb = render(&scene);
        let file = format!("{}.png", scene.name);
        if let Err(err) = write_png(&fb, &out_dir.join(&file), SCALE) {
            eprintln!("{file}: {err}");
            return ExitCode::FAILURE;
        }
        let _ = write!(
            index,
            "## {}\n\n![{}]({file})\n\n",
            scene.title, scene.title
        );
        println!("{file}");
    }
    if let Err(err) = std::fs::write(out_dir.join("README.md"), index) {
        eprintln!("README.md: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
