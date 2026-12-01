//! Piper: offline neural TTS, the same engine and voice model NEO uses
//! (en_US-joe-medium). Each sentence is rendered in one pass so intonation
//! stays natural, then joined with shaped pauses.

use super::audio::{self, Pcm};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
static JOB: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct PiperModel {
    pub stem: String,
    pub path: PathBuf,
    pub rate: u32,
}

pub struct Piper {
    exe: PathBuf,
    model_dirs: Vec<PathBuf>,
}

/// Delivery profile. joe gets NEO's tuned noise settings with a slightly
/// brighter pace, which suits a friendly companion.
struct Profile {
    length_scale: f32,
    noise_scale: f32,
    noise_w: f32,
    pause_scale: f32,
}

fn profile(stem: &str) -> Profile {
    if stem.contains("joe") {
        Profile { length_scale: 1.06, noise_scale: 0.6, noise_w: 0.7, pause_scale: 0.8 }
    } else {
        Profile { length_scale: 1.0, noise_scale: 0.667, noise_w: 0.8, pause_scale: 0.75 }
    }
}

impl Piper {
    pub fn locate(resource_dir: Option<&Path>, data_dir: &Path) -> Option<Self> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(r) = resource_dir {
            candidates.push(r.join("piper"));
            candidates.push(r.join("resources").join("piper"));
        }
        // Development: run from src-tauri.
        candidates.push(PathBuf::from("resources").join("piper"));
        let dir = candidates.into_iter().find(|d| d.join("piper.exe").exists())?;
        // Piper runs with its own folder as working directory, so every path must be absolute.
        // (std::path::absolute avoids the \\?\ prefix that canonicalize adds.)
        let dir = std::path::absolute(&dir).unwrap_or(dir);
        let dir = PathBuf::from(dir.to_string_lossy().trim_start_matches(r"\\?\").to_string());
        let mut model_dirs = Vec::new();
        if let Some(parent) = dir.parent() {
            model_dirs.push(parent.join("voices"));
        }
        // User-supplied voices: drop any Piper .onnx + .onnx.json pair here.
        model_dirs.push(data_dir.join("voices"));
        log::info!("piper found at {}", dir.display());
        Some(Self { exe: dir.join("piper.exe"), model_dirs })
    }

    pub fn models(&self) -> Vec<PiperModel> {
        let mut out: Vec<PiperModel> = Vec::new();
        for dir in &self.model_dirs {
            let Ok(rd) = std::fs::read_dir(dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) != Some("onnx") {
                    continue;
                }
                let cfg = PathBuf::from(format!("{}.json", p.display()));
                if !cfg.exists() {
                    continue;
                }
                let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
                if out.iter().any(|m| m.stem == stem) {
                    continue;
                }
                out.push(PiperModel { rate: model_rate(&cfg), stem, path: p });
            }
        }
        out.sort_by(|a, b| a.stem.cmp(&b.stem));
        out
    }

    pub fn synth(&self, text: &str, model: &PiperModel, rate: f32, cancelled: &dyn Fn() -> bool) -> Result<Pcm, String> {
        let prof = profile(&model.stem);
        let segs = phrasing(text);
        if segs.is_empty() {
            return Err("nothing to say".into());
        }
        let job = JOB.fetch_add(1, Ordering::Relaxed);
        let work = std::env::temp_dir().join(format!("aqua-tts-{}-{job}", std::process::id()));
        std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let result = self.render(&segs, model, &prof, rate, &work, cancelled);
        let _ = std::fs::remove_dir_all(&work);
        result
    }

    fn render(
        &self,
        segs: &[(String, f32)],
        model: &PiperModel,
        prof: &Profile,
        rate: f32,
        work: &Path,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Pcm, String> {
        let length = (prof.length_scale / rate.clamp(0.7, 1.4)).clamp(0.6, 1.6);
        let mut input = String::new();
        let files: Vec<PathBuf> = (0..segs.len()).map(|i| work.join(format!("seg-{i}.wav"))).collect();
        for (i, (text, _)) in segs.iter().enumerate() {
            let line = serde_json::json!({ "text": text, "output_file": files[i].to_string_lossy() });
            input.push_str(&line.to_string());
            input.push('\n');
        }
        let mut child = Command::new(&self.exe)
            .args(["--model"])
            .arg(&model.path)
            .args(["--length_scale", &format!("{length:.3}")])
            .args(["--noise_scale", &prof.noise_scale.to_string()])
            .args(["--noise_w", &prof.noise_w.to_string()])
            .args(["--sentence_silence", "0", "--json-input"])
            .current_dir(self.exe.parent().unwrap_or(Path::new(".")))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("cannot start piper: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(input.as_bytes()).map_err(|e| e.to_string())?;
        }
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(Some(status)) => return Err(format!("piper exited with {status}")),
                Ok(None) => {}
                Err(e) => return Err(e.to_string()),
            }
            if cancelled() || started.elapsed() > Duration::from_secs(45) {
                let _ = child.kill();
                return Err("piper cancelled".into());
            }
            std::thread::sleep(Duration::from_millis(25));
        }

        let mut out: Vec<f32> = Vec::new();
        let mut sr = model.rate;
        for (i, f) in files.iter().enumerate() {
            let Ok(bytes) = std::fs::read(f) else { continue };
            let Ok(mut pcm) = audio::parse_wav(&bytes) else { continue };
            sr = pcm.rate;
            audio::trim_tail(&mut pcm.samples, pcm.rate);
            out.extend(pcm.samples);
            out.extend(audio::silence(pcm.rate, segs[i].1 * prof.pause_scale));
        }
        if out.is_empty() {
            return Err("piper produced no audio".into());
        }
        Ok(Pcm { rate: sr, samples: out })
    }
}

fn model_rate(cfg: &Path) -> u32 {
    std::fs::read_to_string(cfg)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["audio"]["sample_rate"].as_u64())
        .map(|r| r as u32)
        .unwrap_or(22050)
}

/// Split into whole sentences, each with the pause that follows it
/// (the same rhythm rules NEO uses).
pub fn phrasing(text: &str) -> Vec<(String, f32)> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut sentences: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = flat.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        cur.push(*c);
        let end_punct = matches!(c, '.' | '!' | '?');
        let next = chars.get(i + 1).copied();
        if end_punct && (next.is_none() || next == Some(' ')) {
            let s = cur.trim().to_string();
            if s.chars().any(|c| c.is_alphanumeric()) {
                sentences.push(s);
            }
            cur.clear();
        }
    }
    let rest = cur.trim();
    if rest.chars().any(|c| c.is_alphanumeric()) {
        // Piper clips the last word of an utterance with no closing punctuation.
        sentences.push(format!("{}.", rest.trim_end_matches([',', ';', ':'])));
    }
    let n = sentences.len();
    sentences
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let words = s.split_whitespace().count();
            let pause = if i + 1 == n {
                0.25
            } else if s.ends_with("...") {
                0.85
            } else if s.ends_with('?') {
                0.6
            } else if words <= 3 {
                0.7
            } else {
                0.55
            };
            (s, pause)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_sentences() {
        let p = phrasing("Good morning. Your brain called! Would you like water? Sip time");
        assert_eq!(p.len(), 4);
        assert_eq!(p[3].0, "Sip time.");
        assert_eq!(p[3].1, 0.25);
    }
}
