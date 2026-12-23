//! Dateien einer Aufnahme sichern und abgebrochene Aufnahmen beim Start fertigstellen.
//!
//! Liegt als eigene Datei, damit der Host (`cerebro-host`, `wiederherstellung_tests.rs`) sie per
//! `#[path]` einbindet und prüft: Die Firmware lässt auf dem PC keine Tests laufen. Darf nur
//! `std`, `serde_json` und `cerebro-core` benutzen.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use cerebro_core::recording::{
    BYTES_PER_SAMPLE, Kind, Metadata, SAMPLE_RATE, SyncState, UNFINISHED, WAV_HEADER_LEN,
    recording_start, wav_header,
};

/// Setzt den WAV-Kopf auf die Dateilänge, kehrt ans Ende zurück und sichert alles auf die
/// Karte: Erst mit `sync_all` stehen Größe und Ton auch nach einem Stromausfall da (`flush`
/// tut bei `File` nichts). Liefert die Tonbytes.
pub fn write_header(wav: &mut File) -> io::Result<u32> {
    let end = wav.seek(SeekFrom::End(0))?;
    let audio = u32::try_from(end.saturating_sub(WAV_HEADER_LEN as u64)).unwrap_or(u32::MAX);
    wav.seek(SeekFrom::Start(0))?;
    wav.write_all(&wav_header(audio))?;
    wav.seek(SeekFrom::End(0))?;
    wav.sync_all()?;
    Ok(audio)
}

/// Schreibt das Metadaten-JSON und sichert es auf die Karte.
pub fn write_metadata(path: &Path, meta: &Metadata<'_>) -> io::Result<()> {
    let mut json = String::new();
    meta.write_json(&mut json).map_err(io::Error::other)?;
    write_synced(path, &json)
}

fn write_synced(path: &Path, text: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// Stellt abgebrochene Aufnahmen unter `root` fertig (Kopf und Dauer aus der Dateigröße),
/// damit Upload, KI und Listen sie finden; liefert ihre Zahl und die Fehler. Nicht während
/// einer Aufnahme aufrufen. Marker und Pausen seit dem Aufnahmebeginn sind verloren.
///
/// shortcut: Liest bei jedem Start jedes Metadaten-JSON; bei einigen Tausend Aufnahmen
/// dauert das, dann nur die neuesten Tage prüfen.
pub fn run(root: &Path) -> (usize, Vec<String>) {
    let Ok(days) = fs::read_dir(root.join("aufnahmen")) else {
        return (0, Vec::new());
    };
    // `extend` statt `collect`: Das sortiert ab 21 Einträgen mit 4 KB auf dem Stapel, und der
    // Haupttask hat nur 8 KB.
    let mut ids: BTreeSet<(PathBuf, String)> = BTreeSet::new();
    let found = days
        .flatten()
        .filter_map(|day| fs::read_dir(day.path()).ok())
        .flat_map(|files| files.flatten())
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            let id = name
                .strip_suffix(".wav")
                .or_else(|| name.strip_suffix(".json"))?;
            // Lässt nur Kennungen durch, also nicht `<id>.einordnung`.
            recording_start(id)?;
            Some((file.path().parent()?.to_owned(), id.to_owned()))
        });
    ids.extend(found);
    let (mut repaired, mut errors) = (0, Vec::new());
    for (dir, id) in ids {
        match repair(&dir, &id) {
            Ok(done) => repaired += usize::from(done),
            Err(err) => errors.push(format!("{id}: {err}")),
        }
    }
    (repaired, errors)
}

/// `true`, wenn die Aufnahme abgebrochen war und jetzt vollständig ist.
fn repair(dir: &Path, id: &str) -> io::Result<bool> {
    let (wav_path, json_path) = (
        dir.join(format!("{id}.wav")),
        dir.join(format!("{id}.json")),
    );
    // Strom weg beim Ersetzen (`sd::replace`): Die neue Fassung liegt vollständig daneben.
    let tmp = dir.join(format!("{id}.json.tmp"));
    if !json_path.exists()
        && fs::read_to_string(&tmp)
            .is_ok_and(|t| serde_json::from_str::<serde_json::Value>(&t).is_ok())
    {
        fs::rename(&tmp, &json_path)?;
    }
    let text = match fs::read_to_string(&json_path) {
        Ok(text) => text,
        Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::InvalidData) => {
            String::new()
        }
        // Lesefehler der Karte: Die Metadaten können in Ordnung sein, nicht überschreiben.
        Err(err) => return Err(err),
    };
    let valid = serde_json::from_str::<serde_json::Value>(&text).is_ok();
    let unfinished = valid && text.contains(UNFINISHED);
    if valid && !unfinished {
        return Ok(false);
    }
    let size = match fs::metadata(&wav_path) {
        Ok(meta) => meta.len(),
        Err(err) if err.kind() == ErrorKind::NotFound => 0,
        Err(err) => return Err(err),
    };
    if size <= WAV_HEADER_LEN as u64 {
        // Ohne Ton gibt es nichts zu verarbeiten; das JSON würde sonst ewig warten.
        if unfinished {
            fs::remove_file(&json_path)?;
        }
        return Ok(false);
    }
    let audio = write_header(&mut OpenOptions::new().read(true).write(true).open(&wav_path)?)?;
    let duration_ms = (audio / (SAMPLE_RATE * BYTES_PER_SAMPLE / 1000)).max(1);
    if unfinished {
        let done = format!("\"dauer_ms\": {duration_ms},");
        write_synced(&json_path, &text.replacen(UNFINISHED, &done, 1))?;
    } else if let Some(start) = recording_start(id) {
        let meta = Metadata {
            id,
            start: &start,
            // Wie bei alten Aufnahmen ohne das Feld: Hinweise auf eine falsche Uhr fehlen.
            clock_ok: true,
            kind: Kind::Note,
            plugin: "auto",
            sync: SyncState::Pending,
            duration_ms,
            markers: &[],
            pauses: &[],
        };
        write_metadata(&json_path, &meta)?;
    }
    Ok(true)
}
