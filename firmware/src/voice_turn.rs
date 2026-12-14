//! Device-side voice turn: record, ask the Bridge, speak the answer.
//!
//! One key press captures a short utterance, the Bridge transcribes, thinks and
//! synthesises, and the device plays the returned WAV. Everything is synchronous
//! on the main loop so a single press has an obvious start and end.

use anyhow::{bail, Context, Result};
use embedded_svc::http::client::Client as HttpClient;
use embedded_svc::http::Method;
use esp_idf_svc::http::client::{Configuration as HttpConfiguration, EspHttpConnection};
use log::info;
use std::{
    fs,
    io::Write as StdWrite,
    path::{Path, PathBuf},
};

use crate::{audio::espidf::AudioRuntime, voice_notes::VoiceMicGain};

/// Recording length for one turn.
pub const TURN_RECORD_MS: u32 = 6_000;
const SAMPLE_RATE: u32 = 16_000;
const CHUNK: usize = 3_200; // 100 ms of mono PCM16
const MAX_RESPONSE: usize = 8_192;

/// What happened, for the status line and the serial log.
#[derive(Clone, Debug)]
pub struct TurnSummary {
    pub question: String,
    pub reply: String,
    pub recorded_bytes: usize,
    pub audio_bytes: usize,
}

/// Run one full turn against the Bridge.
pub fn run<'d, I2C>(
    audio: &mut AudioRuntime<'d, I2C>,
    bridge: &str,
    token: &str,
    work_dir: &Path,
) -> Result<TurnSummary>
where
    I2C: embedded_hal::i2c::I2c,
    I2C::Error: core::fmt::Debug,
{
    fs::create_dir_all(work_dir).with_context(|| format!("create {} failed", work_dir.display()))?;
    // Immediate feedback: one short tone confirms the press and also proves the
    // amplifier path before any network work happens.
    match audio.apply_request(crate::audio::AudioUiRequest::PlayTestChime) {
        Ok(marker) => info!("rustmix-wave=voice-turn stage=chime marker={marker}"),
        Err(error) => log::warn!("rustmix-wave=voice-turn stage=chime status=failed error={error:#}"),
    }
    std::thread::sleep(core::time::Duration::from_millis(200));
    let (wav, peak) = capture(audio, work_dir)?;
    let recorded_bytes = fs::metadata(&wav)?.len() as usize;
    info!("rustmix-wave=voice-turn stage=recorded bytes={recorded_bytes}");

    let body = fs::read(&wav)?;
    let answer = post_wav(bridge, token, &body, peak)?;
    info!(
        "rustmix-wave=voice-turn stage=answered question-chars={} reply-chars={}",
        answer.question.chars().count(),
        answer.reply.chars().count()
    );

    let reply_path = work_dir.join("REPLY.WAV");
    download(bridge, token, &answer.audio, &reply_path)?;
    let audio_bytes = fs::metadata(&reply_path)?.len() as usize;
    info!("rustmix-wave=voice-turn stage=downloaded bytes={audio_bytes}");

    play(audio, &reply_path)?;
    info!("rustmix-wave=voice-turn stage=played");

    Ok(TurnSummary {
        question: answer.question,
        reply: answer.reply,
        recorded_bytes,
        audio_bytes,
    })
}

fn capture<'d, I2C>(
    audio: &mut AudioRuntime<'d, I2C>,
    work_dir: &Path,
) -> Result<(PathBuf, u16)>
where
    I2C: embedded_hal::i2c::I2c,
    I2C::Error: core::fmt::Debug,
{
    let path = work_dir.join("TURN.WAV");
    let mut mono = vec![0u8; CHUNK];
    let mut stereo = vec![0u8; CHUNK * 2];
    let mut pcm: Vec<u8> = Vec::with_capacity(SAMPLE_RATE as usize * 2 * 4);
    let mut peak: u16 = 0;
    info!("rustmix-wave=voice-turn stage=recording-start target-bytes={}", SAMPLE_RATE as usize * 2 * 4);
    audio.begin_voice_recording()?;
    let target = SAMPLE_RATE as usize * 2 * (TURN_RECORD_MS as usize / 1000);
    let deadline = std::time::Instant::now() + core::time::Duration::from_millis(u64::from(TURN_RECORD_MS) + 3_000);
    while pcm.len() < target && std::time::Instant::now() < deadline {
        let metrics = audio.read_voice_pcm_mono(&mut stereo, &mut mono, VoiceMicGain::Boost)?;
        if metrics.bytes == 0 {
            // The I2S FIFO needs time to fill; spinning without a pause starves it.
            std::thread::sleep(core::time::Duration::from_millis(5));
            continue;
        }
        peak = peak.max(metrics.peak);
        pcm.extend_from_slice(&mono[..metrics.bytes]);
    }
    audio.finish_voice_recording()?;
    info!(
        "rustmix-wave=voice-turn stage=recording-done bytes={} peak={}",
        pcm.len(),
        peak
    );
    write_wav(&path, &pcm)?;
    Ok((path, peak))
}

fn write_wav(path: &Path, pcm: &[u8]) -> Result<()> {
    let data_len = pcm.len() as u32;
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm);
    fs::write(path, out).with_context(|| format!("write {} failed", path.display()))?;
    Ok(())
}

struct Answer {
    question: String,
    reply: String,
    audio: String,
}

fn connection() -> Result<EspHttpConnection> {
    let config = HttpConfiguration {
        buffer_size: Some(4096),
        buffer_size_tx: Some(4096),
        timeout: Some(core::time::Duration::from_secs(60)),
        ..HttpConfiguration::default()
    };
    EspHttpConnection::new(&config).context("bridge connection failed")
}

fn post_wav(bridge: &str, token: &str, body: &[u8], peak: u16) -> Result<Answer> {
    let url = format!("{bridge}/v1/voice");
    let auth = format!("Bearer {token}");
    let length = body.len().to_string();
    let peak = peak.to_string();
    let mut connection = connection()?;
    // Without an explicit Content-Length the ESP client streams the body as
    // chunked, which the Bridge cannot size up front.
    connection.initiate_request(
        Method::Post,
        &url,
        &[
            ("Authorization", auth.as_str()),
            ("Content-Type", "audio/wav"),
            ("Content-Length", length.as_str()),
            ("Connection", "close"),
            ("X-Session", "moonlight-device"),
            ("X-Peak", peak.as_str()),
        ],
    )?;
    connection.write_all(body)?;
    connection.initiate_response()?;
    let status = connection.status();
    let text = read_body(&mut connection, MAX_RESPONSE)?;
    if status != 200 {
        bail!("bridge rejected the turn: status={status} body={text}");
    }
    Ok(Answer {
        question: json_field(&text, "question").unwrap_or_default(),
        reply: json_field(&text, "reply").unwrap_or_default(),
        audio: json_field(&text, "audio").ok_or_else(|| anyhow_no_audio())?,
    })
}

fn anyhow_no_audio() -> anyhow::Error {
    anyhow::anyhow!("bridge response has no audio path")
}

fn read_body(connection: &mut EspHttpConnection, limit: usize) -> Result<String> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let read = connection.read(&mut chunk)?;
        if read == 0 || buffer.len() >= limit {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    Ok(String::from_utf8_lossy(&buffer).into_owned())
}

fn json_field(body: &str, name: &str) -> Option<String> {
    let needle = format!("\"{name}\"");
    let start = body.find(&needle)? + needle.len();
    let rest = &body[start..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let mut chars = after.strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(character) = chars.next() {
        match character {
            '"' => return Some(out),
            '\\' => {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            }
            other => out.push(other),
        }
    }
    None
}

fn download(bridge: &str, token: &str, path: &str, target: &Path) -> Result<()> {
    let url = format!("{bridge}{path}");
    let auth = format!("Bearer {token}");
    let mut connection = connection()?;
    connection.initiate_request(Method::Get, &url, &[("Authorization", auth.as_str())])?;
    connection.initiate_response()?;
    if connection.status() != 200 {
        bail!("audio request failed: status={}", connection.status());
    }
    let mut file = fs::File::create(target)?;
    let mut chunk = [0u8; 1024];
    loop {
        let read = connection.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        StdWrite::write_all(&mut file, &chunk[..read])?;
    }
    Ok(())
}


fn play<'d, I2C>(audio: &mut AudioRuntime<'d, I2C>, path: &Path) -> Result<()>
where
    I2C: embedded_hal::i2c::I2c,
    I2C::Error: core::fmt::Debug,
{
    let bytes = fs::read(path)?;
    let pcm = crate::voice_wav::pcm_payload(&bytes).ok_or_else(|| anyhow::anyhow!("reply WAV has no data chunk"))?;
    if pcm.len() < 2 {
        bail!("reply audio is empty");
    }
    audio.begin_voice_note_playback()?;
    let state = audio.snapshot();
    log::info!(
        "rustmix-wave=voice-turn stage=playback-start muted={} amp={} volume={} pcm-bytes={}",
        state.muted,
        state.amplifier_enabled,
        state.volume_percent,
        pcm.len()
    );
    let mut stereo = vec![0u8; CHUNK * 2];
    for chunk in pcm.chunks(CHUNK) {
        if chunk.len() < 2 {
            break;
        }
        audio.write_voice_pcm16_mono(chunk, &mut stereo)?;
    }
    audio.finish_voice_note_playback()?;
    Ok(())
}

/// Temporary diagnostic: mirror one key event to the Bridge so the event stream
/// can be inspected without a serial session attached.
pub fn mirror_key(bridge: &str, marker: &str) {
    if let Ok(mut connection) = connection() {
        let url = format!("{bridge}/k/{marker}");
        let _ = connection.initiate_request(Method::Get, &url, &[]);
        let _ = connection.initiate_response();
    }
}

/// Play a fixed 1 kHz tone at 80% full scale.
///
/// Used at boot as a hardware check: if this is inaudible the fault is in the
/// codec or amplifier, not in the network or WAV path.
pub fn play_test_tone<'d, I2C>(audio: &mut AudioRuntime<'d, I2C>) -> Result<()>
where
    I2C: embedded_hal::i2c::I2c,
    I2C::Error: core::fmt::Debug,
{
    const TONE_HZ: f32 = 1_000.0;
    const SECONDS: u32 = 2;
    audio.begin_voice_note_playback()?;
    let mut stereo = vec![0u8; CHUNK * 2];
    let total = (SAMPLE_RATE * SECONDS) as usize / 2;
    let mut buffer = Vec::with_capacity(CHUNK);
    for index in 0..total {
        let t = (index * 2) as f32 / SAMPLE_RATE as f32;
        let value = (core::f32::consts::TAU * TONE_HZ * t).sin() * 26_000.0;
        let sample = value as i16;
        buffer.extend_from_slice(&sample.to_le_bytes());
        if buffer.len() >= CHUNK {
            audio.write_voice_pcm16_mono(&buffer, &mut stereo)?;
            buffer.clear();
        }
    }
    audio.finish_voice_note_playback()?;
    Ok(())
}
