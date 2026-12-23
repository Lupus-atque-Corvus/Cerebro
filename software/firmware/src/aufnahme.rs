//! Aufnahme (F3): schreibt 16 kHz, 16 Bit, mono als WAV auf die microSD, dazu
//! Metadaten-JSON, Marker und Pausen (`cerebro_core::recording`).
//!
//! Die Tonquelle steckt hinter [`AudioSource`]. Nach `test quelle zaehler` liefert
//! [`RampSource`] einen Zähler statt Ton; so lässt sich der Weg bis auf die Karte prüfen
//! (jede verlorene oder doppelte Probe fällt auf). Ohne Codec gibt es keine Aufnahme.
//!
//! Regeln (Spezifikation 3.3): Die LED leuchtet, sobald aufgenommen wird; der Motor
//! bleibt aus. Beides erzwingt `rueckmeldung`; der Aufnahmebeginn folgt erst nach dem
//! Startmuster, damit zwischen Startpuls und Aufnahme mindestens 150 ms liegen.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TrySendError, channel, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cerebro_core::feedback::{Cue, pattern_len_ms};
use cerebro_core::manifest::ManifestPlugin;
use cerebro_core::recording::{
    Kind, Metadata, SAMPLE_RATE, START_MIN_FREE, STOP_MIN_FREE, Session, Source, SyncState,
    WAV_HEADER_LEN, block_offset, choose_source, recording_id, recording_path,
};
use cerebro_core::rtc::DateTime;
use cerebro_core::ui::data::{Date, Time};
use cerebro_core::ui::state::{Action, ErrorKind, Event};
use esp_idf_svc::sys;
use log::{info, warn};

use crate::bus::{self, Bus};
use crate::rueckmeldung::Rueckmeldung;
use crate::wiederherstellung::{write_header, write_metadata};

/// Wurzel auf der Karte (Spezifikation 6).
pub const ROOT: &str = "/cerebro";
/// Karte im Dateisystem der Firmware.
const MOUNT: &str = crate::sd::MOUNT_POINT;
/// Proben je Lesevorgang (64 ms).
const CHUNK: usize = 1024;
/// Platz je Block zwischen Lese- und Schreib-Thread, knapp über 16 KB: `malloc` legt nur
/// Anforderungen über `CONFIG_SPIRAM_MALLOC_ALWAYSINTERNAL` (16384 Byte, Grenze inklusiv)
/// ins PSRAM. Darunter füllten die Blöcke bei einem Kartenstau den internen RAM, bis kleine
/// Objekte (Arc, Kanäle) ins PSRAM ausweichen, wo Rust-Atomics (S32C1I) nicht funktionieren.
/// Gefüllt werden 8192 Proben (8 × `CHUNK`).
const BLOCK: usize = 8200;
/// Blöcke im Puffer: 64 × 512 ms ≈ 32 s, belegt nur bei Stau (dann bis 1 MB PSRAM). Einzelne
/// Schreibvorgänge auf die Karte dauern bis 3,6 s (Messung 19.12.2026), und mehrere folgen
/// aufeinander: 16 Blöcke (8 s) liefen in einer Aufnahme von 20 min über (23.12.2026). Der
/// I²S-DMA-Puffer fasst nur 0,5 s.
const BLOCKS: usize = 64;
/// So oft wird der WAV-Kopf mit der aktuellen Länge überschrieben und die Datei auf die Karte
/// gesichert. Nach einem Stromausfall fehlt höchstens diese Zeit plus der Ton im Puffer; den
/// Rest macht `wiederherstellung` beim nächsten Start sichtbar.
const HEADER_REFRESH: Duration = Duration::from_secs(5);

/// Pfad der letzten Aufnahme für die Prüfung per Konsole.
static LAST_WAV: Mutex<Option<String>> = Mutex::new(None);

/// Quelle für 16-Bit-Proben bei 16 kHz.
pub trait AudioSource: Send {
    /// Füllt `out` mit mindestens einer Probe und blockiert, bis sie da sind.
    ///
    /// # Errors
    ///
    /// Wenn die Quelle ausfällt.
    fn read(&mut self, out: &mut [i16]) -> io::Result<usize>;
}

/// Prüfquelle: Zähler, der bei jeder Probe um 1 steigt und überläuft. Gibt die
/// Proben im Takt der Echtzeit ab, wie es ein Codec täte.
pub struct RampSource {
    start: Instant,
    produced: u64,
}

impl RampSource {
    /// Beginnt bei Probe 0 jetzt.
    #[must_use]
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            produced: 0,
        }
    }
}

impl Default for RampSource {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioSource for RampSource {
    fn read(&mut self, out: &mut [i16]) -> io::Result<usize> {
        loop {
            let due = self.start.elapsed().as_micros() * u128::from(SAMPLE_RATE) / 1_000_000;
            let due = u64::try_from(due).unwrap_or(u64::MAX);
            let available = due.saturating_sub(self.produced);
            if available >= 256 {
                let n = usize::try_from(available)
                    .unwrap_or(usize::MAX)
                    .min(out.len());
                for sample in &mut out[..n] {
                    // Absichtlich abgeschnitten: der Zähler läuft über.
                    #[allow(clippy::cast_possible_truncation)]
                    {
                        *sample = self.produced as i16;
                    }
                    self.produced += 1;
                }
                return Ok(n);
            }
            std::thread::sleep(Duration::from_millis(4));
        }
    }
}

/// Liest die Quelle in eigenem Thread und reicht volle Blöcke weiter, damit langsame
/// Schreibvorgänge auf die Karte keine Proben kosten. Nach `stop` geht der angefangene Block
/// gekürzt hinaus, dann endet der Thread.
fn spawn_reader(
    mut source: Box<dyn AudioSource>,
    stop: Arc<AtomicBool>,
) -> io::Result<(Blocks, JoinHandle<()>)> {
    let (tx, rx) = sync_channel(BLOCKS);
    let handle = std::thread::Builder::new()
        .name("aufnahme-lesen".into())
        .stack_size(6 * 1024)
        .spawn(move || {
            loop {
                let mut block = vec![0i16; BLOCK];
                let mut filled = 0;
                let result = loop {
                    match source.read(&mut block[filled..filled + CHUNK]) {
                        Ok(n) => filled += n,
                        Err(err) => break Err(err),
                    }
                    if filled + CHUNK > BLOCK || stop.load(Ordering::Relaxed) {
                        block.truncate(filled);
                        break Ok((Instant::now(), block));
                    }
                };
                let last = result.is_err() || stop.load(Ordering::Relaxed);
                let sent = match tx.try_send(result) {
                    Ok(()) => true,
                    Err(TrySendError::Full(result)) => {
                        // Der Schreib-Thread kommt nicht nach; ab hier läuft der I²S-Puffer über.
                        warn!("Aufnahme: Puffer voll, Ton kann verloren gehen");
                        tx.send(result).is_ok()
                    }
                    Err(TrySendError::Disconnected(_)) => false,
                };
                if !sent || last {
                    info!(
                        "Lese-Thread Ende, Stapelreserve {} B",
                        crate::stack_reserve()
                    );
                    return;
                }
            }
        })?;
    Ok((rx, handle))
}

/// Volle Blöcke vom Lese-Thread, dazu wann die letzte Probe ankam.
type Blocks = Receiver<io::Result<(Instant, Vec<i16>)>>;

enum Cmd {
    Marker,
    Pause,
}

/// Ergebnis einer beendeten Aufnahme.
#[derive(Debug)]
pub struct Finished {
    /// Kennung.
    pub id: String,
    /// Pfad der WAV-Datei.
    pub wav_path: String,
    /// Gesamtdauer in ms.
    pub duration_ms: u32,
    /// Geschriebene Tonbytes.
    pub audio_bytes: u32,
    /// Längster einzelner Schreibvorgang auf die Karte in ms, Sichern eingeschlossen.
    pub worst_write_ms: u32,
    /// Weshalb die Aufnahme vorzeitig endete; der Ton bis dahin ist gespeichert.
    pub error: Option<io::Error>,
}

/// Laufende Aufnahme im eigenen Thread.
pub struct Recorder {
    /// Befehl und Zeitpunkt des Tastendrucks.
    tx: Sender<(Instant, Cmd)>,
    /// Beendet das Lesen sofort, auch während das Schreiben auf die Karte wartet.
    stop: Arc<AtomicBool>,
    handle: JoinHandle<io::Result<Finished>>,
}

impl Recorder {
    fn start(
        source: Box<dyn AudioSource>,
        start: DateTime,
        clock_ok: bool,
        suffix: u16,
        plugin: &'static str,
    ) -> io::Result<Self> {
        let id = recording_id(&start, suffix);
        let root = format!("{MOUNT}{ROOT}");
        let wav_path = recording_path(&root, &start, id.as_str(), "wav");
        let json_path = recording_path(&root, &start, id.as_str(), "json");
        if let Some(dir) = Path::new(wav_path.as_str()).parent() {
            fs::create_dir_all(dir)?;
        }
        // Nie eine vorhandene Aufnahme überschreiben (Ersatzdatum, gleiche Zufallszahl).
        let mut wav = File::create_new(wav_path.as_str())?;
        write_header(&mut wav)?;
        // Schon jetzt, damit Plugin und Beginn einen Stromausfall überstehen.
        write_metadata(
            Path::new(json_path.as_str()),
            &metadata(id.as_str(), &start, clock_ok, plugin, None),
        )?;
        let (tx, rx) = channel::<(Instant, Cmd)>();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let id = id.as_str().to_owned();
        let wav_path = wav_path.as_str().to_owned();
        let json_path = json_path.as_str().to_owned();
        let handle = std::thread::Builder::new()
            .name("aufnahme".into())
            // Gemessen (F3, k22) rund 6 KB belegt; 16 KB lassen Reserve, mehr passt neben den I²S-DMA-Puffern nicht.
            .stack_size(16 * 1024)
            .spawn(move || {
                let t0 = Instant::now();
                let ms = |at: Instant| {
                    u32::try_from(at.saturating_duration_since(t0).as_millis()).unwrap_or(u32::MAX)
                };
                // Ende des letzten geschriebenen Blocks; die Nachschreibzeit gehört nicht zur Dauer.
                let mut end_ms = 0;
                let mut session = Session::new();
                let (blocks, reader) = spawn_reader(source, Arc::clone(&stop))?;
                let mut worst_write_ms = 0;
                let mut card_full = false;
                // Rumpf als Closure, damit der Lese-Thread auch nach einem Fehler beendet und
                // gejoint und die Aufnahme abgeschlossen wird.
                let result = (|| -> io::Result<()> {
                    // Marker und Pausen warten hier auf den Block, in den sie fallen: Bei einem
                    // Kartenstau liegen die Blöcke bis 32 s zurück.
                    let mut waiting: VecDeque<(u32, Cmd)> = VecDeque::new();
                    let mut bytes = Vec::with_capacity(BLOCK * 2);
                    let mut timed = |write: &mut dyn FnMut() -> io::Result<()>| {
                        let t = Instant::now();
                        let result = write();
                        let took = u32::try_from(t.elapsed().as_millis()).unwrap_or(u32::MAX);
                        worst_write_ms = worst_write_ms.max(took);
                        result
                    };
                    let mut header_at = Instant::now();
                    'run: loop {
                        // Nach dem Stopp bis zum letzten (gekürzten) Block weiterschreiben.
                        let Ok(samples) = blocks.recv() else {
                            if stop.load(Ordering::Relaxed) {
                                break 'run;
                            }
                            return Err(io::Error::other("Lese-Thread beendet"));
                        };
                        let (block_end, samples) = samples?;
                        end_ms = ms(block_end);
                        // Nach dem Empfang des Blocks: Was in ihn fällt, ist dann schon da.
                        for (at, cmd) in rx.try_iter() {
                            waiting.push_back((ms(at), cmd));
                        }
                        bytes.clear();
                        let mut from = 0;
                        // Pausierte Proben werden gelesen und verworfen, damit die Quelle nicht überläuft.
                        let mut keep = |paused: bool, range: Range<usize>| {
                            if !paused {
                                bytes.extend(samples[range].iter().flat_map(|s| s.to_le_bytes()));
                            }
                        };
                        while let Some((at, cmd)) = waiting.pop_front_if(|(at, _)| *at <= end_ms) {
                            let to = block_offset(at, end_ms, samples.len()).max(from);
                            keep(session.is_paused(), from..to);
                            from = to;
                            match cmd {
                                Cmd::Marker => session.mark(at),
                                Cmd::Pause => session.toggle_pause(at),
                            };
                        }
                        keep(session.is_paused(), from..samples.len());
                        if !bytes.is_empty() {
                            timed(&mut || wav.write_all(&bytes))?;
                        }
                        if header_at.elapsed() >= HEADER_REFRESH {
                            header_at = Instant::now();
                            timed(&mut || write_header(&mut wav).map(drop))?;
                            if !crate::sd::has_room(STOP_MIN_FREE) {
                                // Ordentliches Ende, solange noch alles auf die Karte passt.
                                card_full = true;
                                stop.store(true, Ordering::Relaxed);
                            }
                            info!(
                                "Aufnahme: {end_ms} ms, Stapelreserve {} B",
                                crate::stack_reserve()
                            );
                        }
                    }
                    Ok(())
                })();
                session.finish(end_ms);
                stop.store(true, Ordering::Relaxed);
                drop(blocks);
                if reader.join().is_err() {
                    warn!("Lese-Thread mit Panik beendet");
                }
                // Auch nach einem Fehler abschließen: Der Ton bis dahin bleibt eine Aufnahme. Neu
                // geöffnet, weil FatFs eine Datei nach einem Schreibfehler sperrt (`fp->err`).
                drop(wav);
                let saved = OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&wav_path)
                    .and_then(|mut wav| write_header(&mut wav))
                    .and_then(|audio_bytes| {
                        if audio_bytes == 0 && result.is_err() {
                            fs::remove_file(&json_path)?;
                            return Err(io::Error::other("kein Ton"));
                        }
                        write_metadata(
                            Path::new(&json_path),
                            &metadata(&id, &start, clock_ok, plugin, Some(&session)),
                        )?;
                        Ok(audio_bytes)
                    });
                let result = match (result, saved) {
                    (result, Ok(audio_bytes)) => Ok(Finished {
                        id,
                        wav_path,
                        duration_ms: session.duration_ms(),
                        audio_bytes,
                        worst_write_ms,
                        error: result
                            .err()
                            .or_else(|| card_full.then(|| io::ErrorKind::StorageFull.into())),
                    }),
                    // Der erste Fehler nennt die Ursache.
                    (Err(err), Err(_)) | (Ok(()), Err(err)) => Err(err),
                };
                if let Err(err) = &result {
                    warn!("Aufnahme-Thread endet mit Fehler: {err}");
                }
                info!(
                    "Aufnahme-Thread Ende, Stapelreserve {} B",
                    crate::stack_reserve()
                );
                result
            })?;
        Ok(Self {
            tx,
            stop: stop_flag,
            handle,
        })
    }
}

/// Metadaten; ohne `session` die Fassung vom Aufnahmebeginn (Dauer 0).
fn metadata<'a>(
    id: &'a str,
    start: &'a DateTime,
    clock_ok: bool,
    plugin: &'a str,
    session: Option<&'a Session>,
) -> Metadata<'a> {
    Metadata {
        id,
        start,
        clock_ok,
        kind: Kind::Note,
        plugin,
        sync: SyncState::Pending,
        duration_ms: session.map_or(0, Session::duration_ms),
        markers: session.map_or(&[], Session::markers),
        pauses: session.map_or(&[], Session::pauses),
    }
}

/// Startmuster läuft, die Aufnahme beginnt danach.
struct Pending {
    plugin: usize,
    at_ms: u64,
}

/// Steuerung der Aufnahme aus der Hauptschleife.
pub struct Aufnahme {
    card: bool,
    bus: Bus,
    recorder: Option<Recorder>,
    pending: Option<Pending>,
    /// Plugins aus dem Manifest (F7); leer heißt „auto“.
    plugins: &'static [ManifestPlugin<'static>],
    /// Ende der laufenden Aufnahme, wenn das Plugin eine Höchstdauer hat.
    deadline_ms: Option<u64>,
    /// Mikrofon; ohne Codec keine Aufnahme.
    audio: Option<crate::audio::Audio>,
    /// Prüfquelle statt Mikrofon (`test quelle zaehler`).
    pub use_ramp: bool,
}

impl Aufnahme {
    /// `card`: ob eine Karte eingehängt ist.
    #[must_use]
    pub const fn new(card: bool, bus: Bus, audio: Option<crate::audio::Audio>) -> Self {
        Self {
            card,
            bus,
            recorder: None,
            pending: None,
            plugins: &[],
            deadline_ms: None,
            audio,
            use_ramp: false,
        }
    }

    /// Plugins aus dem Manifest übernehmen (wirkt ab der nächsten Aufnahme).
    pub const fn set_plugins(&mut self, plugins: &'static [ManifestPlugin<'static>]) {
        self.plugins = plugins;
    }

    /// Ob gerade aufgenommen wird oder der Start bevorsteht.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.recorder.is_some() || self.pending.is_some()
    }

    /// Setzt eine Aktion der Oberfläche um; gibt Ereignisse für die Oberfläche zurück.
    pub fn action(&mut self, action: Action, now_ms: u64, fb: &mut Rueckmeldung) -> Vec<Event> {
        match action {
            Action::StartRecording { plugin, .. } if !self.is_busy() => {
                if !self.card {
                    fb.cue(Cue::Error, now_ms);
                    return vec![Event::Failed(ErrorKind::NoCard)];
                }
                if self.source().is_none() {
                    warn!("Aufnahme abgelehnt: kein Codec");
                    fb.cue(Cue::Error, now_ms);
                    return vec![Event::Failed(ErrorKind::Other)];
                }
                if !crate::sd::has_room(START_MIN_FREE) {
                    warn!("Aufnahme abgelehnt: Karte fast voll");
                    fb.cue(Cue::Error, now_ms);
                    return vec![Event::Failed(ErrorKind::CardFull)];
                }
                fb.cue(Cue::RecordingStart, now_ms);
                self.pending = Some(Pending {
                    plugin,
                    at_ms: now_ms + u64::from(pattern_len_ms(Cue::RecordingStart)),
                });
                Vec::new()
            }
            Action::SetMarker => {
                if let Some(rec) = &self.recorder {
                    let _ = rec.tx.send((Instant::now(), Cmd::Marker));
                    fb.cue(Cue::Marker, now_ms);
                }
                Vec::new()
            }
            Action::TogglePause => {
                if let Some(rec) = &self.recorder {
                    let _ = rec.tx.send((Instant::now(), Cmd::Pause));
                }
                Vec::new()
            }
            Action::StopRecording => self.stop(now_ms, fb),
            _ => Vec::new(),
        }
    }

    /// Regelmäßig aufrufen: startet nach dem Startmuster und bemerkt Fehler der Aufnahme.
    pub fn poll(&mut self, now_ms: u64, fb: &mut Rueckmeldung) -> Vec<Event> {
        if let Some(p) = &self.pending
            && now_ms >= p.at_ms
        {
            let plugin = p.plugin;
            self.pending = None;
            return self.begin(plugin, now_ms, fb);
        }
        if self.deadline_ms.is_some_and(|d| now_ms >= d) {
            info!("Aufnahme: Höchstdauer des Plugins erreicht");
            return self.stop(now_ms, fb);
        }
        if self
            .recorder
            .as_ref()
            .is_some_and(|r| r.handle.is_finished())
        {
            return self.stop(now_ms, fb);
        }
        Vec::new()
    }

    /// Tonquelle der nächsten Aufnahme mit Namen fürs Log.
    fn source(&self) -> Option<(Box<dyn AudioSource>, &'static str)> {
        match (
            choose_source(self.audio.is_some(), self.use_ramp)?,
            &self.audio,
        ) {
            (Source::Counter, _) => Some((Box::new(RampSource::new()), "Prüfquelle")),
            (Source::Microphone, audio) => Some((Box::new(audio.as_ref()?.source()), "Mikrofon")),
        }
    }

    fn begin(&mut self, plugin: usize, now_ms: u64, fb: &mut Rueckmeldung) -> Vec<Event> {
        let (start, clock_ok) =
            bus::with(&self.bus, crate::uhr::read_checked).unwrap_or_else(|| {
                warn!("Aufnahme: Uhr nicht lesbar, Ersatzdatum");
                let start = DateTime {
                    date: Date {
                        year: 2026,
                        month: 1,
                        day: 1,
                    },
                    time: Time::new(0, 0),
                    second: 0,
                };
                (start, false)
            });
        // SAFETY: Liefert nur eine Zufallszahl.
        let suffix = u16::try_from(unsafe { sys::esp_random() } & 0xFFFF).unwrap_or(0);
        let chosen = self.plugins.get(plugin);
        let plugin_id = chosen.map_or("auto", |p| p.id);
        // Schon beim Tastendruck geprüft; nur die Konsole kann die Quelle dazwischen umstellen.
        let Some((source, source_name)) = self.source() else {
            return vec![Event::Failed(ErrorKind::Other)];
        };
        // Vor dem Start, damit keine Probe ohne LED entsteht.
        fb.set_recording(true);
        match Recorder::start(source, start, clock_ok, suffix, plugin_id) {
            Ok(recorder) => {
                info!("Aufnahme gestartet (Plugin {plugin_id}, {source_name})");
                self.deadline_ms = chosen
                    .and_then(|p| p.max_duration_s)
                    .map(|s| now_ms + u64::from(s) * 1000);
                self.recorder = Some(recorder);
                vec![Event::RecordingStarted {
                    plugin,
                    started: start.time,
                }]
            }
            Err(err) => {
                warn!("Aufnahme nicht gestartet: {err}");
                fb.set_recording(false);
                fb.cue(Cue::Error, now_ms);
                vec![Event::Failed(error_kind(&err))]
            }
        }
    }

    fn stop(&mut self, now_ms: u64, fb: &mut Rueckmeldung) -> Vec<Event> {
        self.pending = None;
        self.deadline_ms = None;
        let Some(recorder) = self.recorder.take() else {
            return Vec::new();
        };
        recorder.stop.store(true, Ordering::Relaxed);
        let result = recorder
            .handle
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("Aufnahme-Thread abgestürzt")));
        fb.set_recording(false);
        match result {
            Ok(done) => {
                info!(
                    "Aufnahme gespeichert: {} {} ({} ms, {} Byte Ton, längster Schreibvorgang {} ms)",
                    done.id, done.wav_path, done.duration_ms, done.audio_bytes, done.worst_write_ms
                );
                *LAST_WAV.lock().unwrap_or_else(PoisonError::into_inner) = Some(done.wav_path);
                let Some(err) = done.error else {
                    fb.cue(Cue::RecordingSaved, now_ms);
                    return vec![Event::RecordingSaved];
                };
                warn!("Aufnahme vorzeitig beendet: {err}");
                fb.cue(Cue::Error, now_ms);
                // Gespeichert weckt den Netz-Thread, stehen bleibt die Fehlermeldung.
                vec![Event::RecordingSaved, Event::Failed(error_kind(&err))]
            }
            Err(err) => {
                warn!("Aufnahme fehlgeschlagen: {err}");
                fb.cue(Cue::Error, now_ms);
                vec![Event::Failed(error_kind(&err))]
            }
        }
    }
}

fn error_kind(err: &io::Error) -> ErrorKind {
    if err.kind() == io::ErrorKind::StorageFull {
        ErrorKind::CardFull
    } else {
        ErrorKind::Other
    }
}

/// Liest die letzte Aufnahme zurück und prüft Kopf, Länge und Zähler (Prüfquelle):
/// jede Probe muss die vorige plus 1 sein. Pausen zählen als Sprung. Antwort fürs Log.
#[must_use]
pub fn verify_last() -> String {
    let Some(path) = LAST_WAV
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    else {
        return "keine Aufnahme seit dem Start".to_owned();
    };
    let check = || -> io::Result<String> {
        let mut file = File::open(&path)?;
        let file_len = file.metadata()?.len();
        let mut header = [0u8; WAV_HEADER_LEN];
        file.read_exact(&mut header)?;
        let data_len = u32::from_le_bytes([header[40], header[41], header[42], header[43]]);
        let header_ok = header[..4] == *b"RIFF" && header[8..12] == *b"WAVE";
        let mut buf = vec![0u8; 8192];
        let (mut prev, mut samples, mut jumps) = (None::<i16>, 0u64, 0u64);
        // Pegel fürs Mikrofon: Spitze und Mittel des Betrags.
        let (mut peak, mut abs_sum) = (0u16, 0u64);
        // Ein Lesevorgang kann mitten in einer Probe enden: das Einzelbyte wandert in den nächsten.
        let mut carry: Option<u8> = None;
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            let mut bytes: Vec<u8> = carry.take().into_iter().collect();
            bytes.extend_from_slice(&buf[..n]);
            let (pairs, rest) = bytes.as_chunks::<2>();
            carry = rest.first().copied();
            for pair in pairs {
                let sample = i16::from_le_bytes(*pair);
                if prev.is_some_and(|p| p.wrapping_add(1) != sample) {
                    jumps += 1;
                }
                prev = Some(sample);
                samples += 1;
                peak = peak.max(sample.unsigned_abs());
                abs_sum += u64::from(sample.unsigned_abs());
            }
        }
        let mut text = String::new();
        let _ = write!(
            text,
            "{path}: Datei {file_len} Byte, Kopf {} (Länge {data_len}), {samples} Proben = {} ms, Sprünge im Zähler: {jumps}",
            if header_ok { "ok" } else { "FEHLER" },
            samples * 1000 / u64::from(SAMPLE_RATE)
        );
        let _ = write!(
            text,
            ", Pegel Spitze {peak}, Mittel {}",
            abs_sum.checked_div(samples).unwrap_or(0)
        );
        if u64::from(data_len) + WAV_HEADER_LEN as u64 != file_len {
            text.push_str(", LÄNGE PASST NICHT");
        }
        if let Ok(json) = fs::read_to_string(path.replace(".wav", ".json")) {
            let _ = write!(text, "\nMetadaten: {}", json.replace('\n', " "));
        }
        Ok(text)
    };
    check().unwrap_or_else(|err| format!("Prüfung gescheitert: {err}"))
}
