//! Text-to-speech service.
//!
//! Providers are modular: Piper (neural, offline, NEO's voice) and Windows
//! speech. Adding another provider means producing a `Pcm` from text.
//!
//! One audio thread does all synthesis and playback, so speech never overlaps.
//! Each request gets a generation number; a newer request (or `stop`)
//! supersedes the older one, which is cancelled mid-synthesis or mid-playback.
//! A reminder that replaces another one therefore replaces its voice too.

pub mod audio;
pub mod piper;
pub mod winrt;

use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceInfo {
    pub id: String,
    pub label: String,
    pub engine: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct SpeakRequest {
    pub text: String,
    pub voice_id: String,
    pub rate: f32,
    pub gain: f32,
    pub chime: bool,
    pub speak: bool,
}

struct Shared {
    piper: Option<piper::Piper>,
    generation: AtomicU64,
    speaking: AtomicBool,
    last_error: Mutex<Option<String>>,
}

pub struct Tts {
    tx: Mutex<Sender<(u64, SpeakRequest)>>,
    shared: Arc<Shared>,
}

impl Tts {
    pub fn new(resource_dir: Option<&Path>, data_dir: &Path) -> Self {
        let shared = Arc::new(Shared {
            piper: piper::Piper::locate(resource_dir, data_dir),
            generation: AtomicU64::new(0),
            speaking: AtomicBool::new(false),
            last_error: Mutex::new(None),
        });
        if shared.piper.is_none() {
            log::warn!("piper not found; Windows voices only");
        }
        let (tx, rx) = channel::<(u64, SpeakRequest)>();
        let worker = shared.clone();
        std::thread::Builder::new()
            .name("aqua-audio".into())
            .spawn(move || {
                winrt::ensure_com();
                while let Ok((gen, req)) = rx.recv() {
                    if worker.generation.load(Ordering::SeqCst) != gen {
                        continue; // superseded while queued
                    }
                    worker.speaking.store(true, Ordering::SeqCst);
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&worker, gen, &req)));
                    match result {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => {
                            log::warn!("speech: {e}");
                            *worker.last_error.lock().unwrap() = Some(e);
                        }
                        Err(_) => log::error!("speech thread recovered from a panic"),
                    }
                    worker.speaking.store(false, Ordering::SeqCst);
                }
            })
            .expect("spawn audio thread");
        Self { tx: Mutex::new(tx), shared }
    }

    pub fn say(&self, req: SpeakRequest) {
        if !req.speak && !req.chime {
            return;
        }
        let gen = self.shared.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = self.tx.lock().unwrap().send((gen, req));
    }

    pub fn stop(&self) {
        self.shared.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn last_error(&self) -> Option<String> {
        self.shared.last_error.lock().unwrap().clone()
    }

    pub fn has_piper(&self) -> bool {
        self.shared.piper.as_ref().map(|p| !p.models().is_empty()).unwrap_or(false)
    }

    pub fn voices(&self) -> Vec<VoiceInfo> {
        let mut out = Vec::new();
        if let Some(p) = &self.shared.piper {
            for m in p.models() {
                let (label, detail) = if m.stem == "en_US-joe-medium" {
                    ("Joe".to_string(), "Neural, offline - NEO's voice".to_string())
                } else {
                    (pretty_model(&m.stem), "Neural, offline (Piper)".to_string())
                };
                out.push(VoiceInfo { id: format!("piper:{}", m.stem), label, engine: "piper".into(), detail });
            }
        }
        // WinRT listing needs COM; do it on a short-lived MTA thread.
        let win = std::thread::spawn(winrt::voices).join().unwrap_or_default();
        for v in win {
            out.push(VoiceInfo {
                id: format!("win:{}", v.id),
                label: v.name.replace("Microsoft ", ""),
                engine: "windows".into(),
                detail: format!("Windows voice ({})", v.language),
            });
        }
        out
    }
}

fn pretty_model(stem: &str) -> String {
    let parts: Vec<&str> = stem.split('-').collect();
    let name = parts.get(1).copied().unwrap_or(stem);
    let mut c = name.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => stem.to_string(),
    }
}

/// Clean text for speech: no emoji or symbols that a TTS engine would read out.
pub fn for_speech(text: &str) -> String {
    let mut s: String = text
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || ".,!?'-:;%".contains(*c))
        .collect();
    s = s.replace(" ml", " millilitres").replace("AQUA", "Aqua");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn run(shared: &Shared, gen: u64, req: &SpeakRequest) -> Result<(), String> {
    let cancelled = || shared.generation.load(Ordering::SeqCst) != gen;
    let mut speech: Option<audio::Pcm> = None;
    let mut error: Option<String> = None;

    if req.speak {
        let text = for_speech(&req.text);
        match synth(shared, &text, &req.voice_id, req.rate, &cancelled) {
            Ok(mut pcm) => {
                audio::polish(&mut pcm.samples, pcm.rate);
                speech = Some(pcm);
            }
            Err(e) => error = Some(e),
        }
        if cancelled() {
            return Ok(());
        }
    }

    let rate = speech.as_ref().map(|p| p.rate).unwrap_or(44100);
    // Lead-in: Windows often swallows the first ~150 ms while the device wakes.
    let mut out = audio::silence(rate, 0.2);
    if req.chime {
        out.extend(audio::chime(rate).into_iter().map(|s| s * 0.8));
        out.extend(audio::silence(rate, 0.12));
    }
    if let Some(p) = speech {
        out.extend(p.samples);
    }
    audio::play(out, rate, req.gain, cancelled)?;
    match error {
        Some(e) => Err(e),
        None => {
            *shared.last_error.lock().unwrap() = None;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &std::path::Path, rate: u32, samples: &[f32]) {
        let mut v = Vec::new();
        let n = (samples.len() * 2) as u32;
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + n).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&(rate * 2).to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&n.to_le_bytes());
        for s in samples {
            v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
        std::fs::write(path, v).unwrap();
    }

    fn rms_db(s: &[f32]) -> f32 {
        let voiced: Vec<f32> = s.iter().copied().filter(|x| x.abs() > 0.01).collect();
        let rms = (voiced.iter().map(|x| x * x).sum::<f32>() / voiced.len().max(1) as f32).sqrt();
        20.0 * rms.max(1e-9).log10()
    }

    /// Renders the real voice pipeline to target/voice-*.wav for listening.
    /// Run with: cargo test voice_pipeline -- --ignored --nocapture
    #[test]
    #[ignore]
    fn voice_pipeline() {
        let piper = piper::Piper::locate(None, std::path::Path::new("target")).expect("piper in resources/");
        let models = piper.models();
        let joe = models.iter().find(|m| m.stem == "en_US-joe-medium").expect("joe model");
        let text = for_speech("Good evening. Your brain called. It would like some water.");
        let mut pcm = piper.synth(&text, joe, 1.0, &|| false).expect("piper synth");
        let secs = pcm.samples.len() as f32 / pcm.rate as f32;
        audio::polish(&mut pcm.samples, pcm.rate);
        let full = rms_db(&pcm.samples);
        let gain = crate::settings::Settings::default().voice_gain_linear();
        let quiet: Vec<f32> = pcm.samples.iter().map(|s| s * gain).collect();
        // Compare over identical samples (no threshold), so only the gain differs.
        let plain = |s: &[f32]| 10.0 * (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).log10();
        let reduced = full - (plain(&pcm.samples) - plain(&quiet));
        write_wav(std::path::Path::new("target/voice-full.wav"), pcm.rate, &pcm.samples);
        write_wav(std::path::Path::new("target/voice-minus6db.wav"), pcm.rate, &quiet);
        println!("duration {secs:.2}s, rate {}, level {full:.1} dBFS -> {reduced:.1} dBFS at default gain", pcm.rate);
        assert!(secs > 1.5, "too short: {secs}");
        assert!((full + 18.0).abs() < 1.5, "level {full}");
        assert!(((full - reduced) - 6.0).abs() < 0.2);

        let win = winrt::synth("Windows fallback voice check.", None, 1.0).expect("windows speech");
        println!("windows voice: {:.2}s at {} Hz", win.samples.len() as f32 / win.rate as f32, win.rate);
        assert!(win.samples.len() > win.rate as usize / 2);
    }
}

/// Try the chosen voice, then fall back so a reminder is never silent because
/// one engine failed: Piper -> Windows natural/English voice -> default voice.
fn synth(shared: &Shared, text: &str, voice_id: &str, rate: f32, cancelled: &dyn Fn() -> bool) -> Result<audio::Pcm, String> {
    let mut errors: Vec<String> = Vec::new();
    if let Some(stem) = voice_id.strip_prefix("piper:") {
        if let Some(p) = &shared.piper {
            let models = p.models();
            let model = models.iter().find(|m| m.stem == stem).or_else(|| models.first());
            if let Some(m) = model {
                match p.synth(text, m, rate, cancelled) {
                    Ok(pcm) => return Ok(pcm),
                    Err(e) => errors.push(e),
                }
            } else {
                errors.push("no Piper voice models installed".into());
            }
        } else {
            errors.push("Piper engine not installed".into());
        }
        if cancelled() {
            return Err("cancelled".into());
        }
    }
    let wanted = voice_id.strip_prefix("win:").map(str::to_string);
    let fallback = if wanted.is_none() {
        let all = winrt::voices();
        winrt::preferred_voice(&all).map(|v| v.id.clone())
    } else {
        wanted
    };
    match winrt::synth(text, fallback.as_deref(), rate) {
        Ok(pcm) => {
            if !errors.is_empty() {
                log::warn!("speech fell back to Windows voice: {}", errors.join("; "));
            }
            Ok(pcm)
        }
        Err(e) => {
            errors.push(e);
            Err(errors.join("; "))
        }
    }
}
