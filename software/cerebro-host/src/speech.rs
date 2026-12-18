//! Sprachausgabe über die OpenAI-API (H4, H5): Text zu WAV, 16 kHz, 16 Bit, mono,
//! wie das Gerät es abspielt (Spezifikation 8).

use serde_json::json;

use crate::transcribe::SttConfig;

/// Abtastrate der API bei `response_format: pcm` (16 Bit, mono, little endian).
const API_RATE: u32 = 24_000;
/// Abtastrate des Geräts.
pub const DEVICE_RATE: u32 = 16_000;

/// Erzeugt Sprache und liefert ein WAV mit 16 kHz.
///
/// # Errors
///
/// Netzfehler oder Fehlerantwort der API.
pub async fn speak(
    client: &reqwest::Client,
    config: &SttConfig,
    text: &str,
) -> Result<Vec<u8>, String> {
    let body = json!({
        "model": config.tts_model,
        "voice": config.voice,
        "input": text,
        "response_format": "pcm",
    });
    let response = client
        .post(format!(
            "{}/audio/speech",
            config.base_url.trim_end_matches('/')
        ))
        .bearer_auth(&config.api_key)
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| format!("Anfrage gescheitert: {e}"))?;
    let status = response.status();
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!(
            "API antwortet {status}: {}",
            String::from_utf8_lossy(&bytes)
                .chars()
                .take(300)
                .collect::<String>()
        ));
    }
    let samples: Vec<i16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| i16::from_le_bytes(*b))
        .collect();
    Ok(wav(&resample(&samples, API_RATE, DEVICE_RATE)))
}

/// Lineare Umrechnung der Abtastrate; für Sprache aufs kleine Lautsprecherchen reicht das.
#[must_use]
pub fn resample(input: &[i16], from: u32, to: u32) -> Vec<i16> {
    if input.is_empty() || from == to {
        return input.to_vec();
    }
    let out_len = (input.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    (0..out_len)
        .map(|i| {
            // Position im Eingang in 1/to-Schritten, ohne Gleitkomma.
            let pos = i as u64 * u64::from(from);
            let idx = (pos / u64::from(to)) as usize;
            let frac = (pos % u64::from(to)) as i64;
            let a = i64::from(input[idx]);
            let b = i64::from(*input.get(idx + 1).unwrap_or(&input[idx]));
            i16::try_from(a + (b - a) * frac / i64::from(to)).unwrap_or(0)
        })
        .collect()
}

/// WAV-Datei aus Proben (16 kHz, 16 Bit, mono).
#[must_use]
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = u32::try_from(samples.len() * 2).unwrap_or(u32::MAX);
    let mut v = Vec::with_capacity(44 + samples.len() * 2);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&data_len.saturating_add(36).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&DEVICE_RATE.to_le_bytes());
    v.extend_from_slice(&(DEVICE_RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_keeps_shape_and_length() {
        let input: Vec<i16> = (0..2400).map(|i| (i * 10) as i16).collect();
        let out = resample(&input, 24_000, 16_000);
        assert_eq!(out.len(), 1600);
        // Rampe bleibt Rampe: jede Ausgangsprobe liegt bei 1,5 Eingangsproben.
        assert_eq!(out[0], 0);
        assert_eq!(out[1], 15);
        assert_eq!(out[2], 30);
        assert!(crate::check_wav(&wav(&out)).is_ok());
    }
}
