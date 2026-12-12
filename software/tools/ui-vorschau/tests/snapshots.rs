//! Snapshot-Vergleich: Jede Szene muss Bit für Bit dem eingecheckten PBM
//! entsprechen. Nach einer gewollten Änderung der Gestaltung die Snapshots
//! neu schreiben mit
//! `UPDATE_SNAPSHOTS=1 cargo test -p cerebro-ui-preview`
//! und die neuen PNGs mit `cargo run -p cerebro-ui-preview` erzeugen.

use std::path::PathBuf;

use cerebro_ui_preview::{render, scenes, to_pbm};

fn snapshot_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots")
}

#[test]
fn rendered_screens_match_snapshots() {
    let update = std::env::var_os("UPDATE_SNAPSHOTS").is_some();
    let mut failures = Vec::new();
    for scene in scenes() {
        let actual = to_pbm(&render(&scene));
        let path = snapshot_dir().join(format!("{}.pbm", scene.name));
        if update {
            std::fs::write(&path, &actual).expect("Snapshot schreiben");
            continue;
        }
        match std::fs::read(&path) {
            Ok(expected) if expected == actual => {}
            Ok(_) => failures.push(format!("{}: weicht ab", scene.name)),
            Err(_) => failures.push(format!("{}: Snapshot fehlt", scene.name)),
        }
    }
    assert!(
        failures.is_empty(),
        "{}\nGewollte Änderung? UPDATE_SNAPSHOTS=1 setzen.",
        failures.join("\n")
    );
}

#[test]
fn scene_names_are_unique() {
    let mut names: Vec<_> = scenes().iter().map(|s| s.name).collect();
    let before = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), before);
}
