//! Host auf dem PC. H1: nimmt Aufnahmen vom Gerät an und legt sie ab.
//!
//! Einstellung nur über Umgebungsvariablen, nie im Repository:
//! - `CEREBRO_TOKEN` (Pflicht): Token, das das Gerät sendet
//! - `CEREBRO_ADDR` (Standard `127.0.0.1:8484`): Adresse; für das Heimnetz `0.0.0.0:8484`
//! - `CEREBRO_DATA` (Standard `daten`): Ordner der Ablage
//! - `OPENAI_API_KEY` (optional): schaltet die Transkription ein (H2); dazu optional
//!   `OPENAI_BASE_URL`, `CEREBRO_STT_MODEL` und `CEREBRO_CHAT_MODEL` (Einordnung, H3)

use std::path::PathBuf;

use cerebro_host::transcribe::SttConfig;
use cerebro_host::{Config, app};

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let Ok(token) = std::env::var("CEREBRO_TOKEN") else {
        eprintln!("CEREBRO_TOKEN ist nicht gesetzt; ohne Token startet der Server nicht.");
        return std::process::ExitCode::FAILURE;
    };
    let addr = std::env::var("CEREBRO_ADDR").unwrap_or_else(|_| "127.0.0.1:8484".to_owned());
    let data_dir =
        PathBuf::from(std::env::var("CEREBRO_DATA").unwrap_or_else(|_| "daten".to_owned()));
    let stt = SttConfig::from_env();
    match &stt {
        Some(c) => println!(
            "Transkription und Einordnung an: {}, {} ({})",
            c.model, c.chat_model, c.base_url
        ),
        None => println!("Transkription aus (OPENAI_API_KEY nicht gesetzt)"),
    }
    let router = match app(Config {
        data_dir,
        token,
        stt,
    }) {
        Ok(router) => router,
        Err(err) => {
            eprintln!("{err}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Adresse {addr} nicht nutzbar: {err}");
            return std::process::ExitCode::FAILURE;
        }
    };
    println!("cerebro-host lauscht auf {addr}");
    if let Err(err) = axum::serve(listener, router).await {
        eprintln!("Server beendet: {err}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
