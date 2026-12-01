//! Audio helpers: WAV decoding, light voice shaping, the appearance chime and
//! playback.
//!
//! Playback goes through rodio/WASAPI in shared mode, which gives AQUA its own
//! audio session. The speech gain is applied to AQUA's stream only (it also
//! shows up as "AQUA" in the Windows volume mixer). The system master volume
//! is never read or changed.

use std::f32::consts::PI;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Pcm {
    pub rate: u32,
    pub samples: Vec<f32>,
}

fn u16le(b: &[u8], i: usize) -> Option<u16> {
    b.get(i..i + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn u32le(b: &[u8], i: usize) -> Option<u32> {
    b.get(i..i + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Decode a PCM16 or float32 WAV file and mix it down to mono.
pub fn parse_wav(bytes: &[u8]) -> Result<Pcm, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let mut pos = 12;
    let (mut format, mut channels, mut rate, mut bits) = (0u16, 0u16, 0u32, 0u16);
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32le(bytes, pos + 4).unwrap_or(0) as usize;
        let body_start = pos + 8;
        // Streams sometimes write 0 or 0xFFFFFFFF for the data size: take the rest.
        let body_end = if size == 0 || size == u32::MAX as usize || body_start + size > bytes.len() {
            bytes.len()
        } else {
            body_start + size
        };
        let body = &bytes[body_start..body_end];
        match id {
            b"fmt " => {
                format = u16le(body, 0).unwrap_or(0);
                channels = u16le(body, 2).unwrap_or(1).max(1);
                rate = u32le(body, 4).unwrap_or(22050);
                bits = u16le(body, 14).unwrap_or(16);
                if format == 0xFFFE {
                    // WAVE_FORMAT_EXTENSIBLE: the sub-format GUID starts at offset 24.
                    format = u16le(body, 24).unwrap_or(1);
                }
            }
            b"data" => {
                data = Some(body);
                break;
            }
            _ => {}
        }
        pos = body_end + (size & 1);
    }
    let data = data.ok_or("WAV has no data chunk")?;
    if rate == 0 {
        return Err("WAV has no format chunk".into());
    }
    let ch = channels as usize;
    let frames: Vec<f32> = match (format, bits) {
        (1, 16) => data
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0)
            .collect(),
        (3, 32) => data
            .chunks_exact(4)
            .map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
            .collect(),
        (1, 32) => data
            .chunks_exact(4)
            .map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2147483648.0)
            .collect(),
        (f, b) => return Err(format!("unsupported WAV format {f}/{b}-bit")),
    };
    let samples = if ch == 1 {
        frames
    } else {
        frames.chunks(ch).map(|c| c.iter().sum::<f32>() / ch as f32).collect()
    };
    Ok(Pcm { rate, samples })
}

/// Remove trailing silence (Piper pads each sentence). The start is never
/// trimmed: that would shave the soft onset of the first consonant.
pub fn trim_tail(samples: &mut Vec<f32>, rate: u32) {
    let threshold = 0.0018; // about -55 dBFS
    let keep = (rate as f32 * 0.06) as usize;
    if let Some(last) = samples.iter().rposition(|s| s.abs() > threshold) {
        samples.truncate((last + keep).min(samples.len()));
    }
}

pub fn silence(rate: u32, seconds: f32) -> Vec<f32> {
    vec![0.0; (rate as f32 * seconds) as usize]
}

/// Gentle voice polish, the same spirit as NEO's ffmpeg chain:
/// a high-pass to remove rumble, a touch of warmth, and loudness levelling
/// so that the user's gain setting means the same thing for every voice.
pub fn polish(samples: &mut [f32], rate: u32) {
    if samples.is_empty() {
        return;
    }
    // 1. High-pass at ~65 Hz (one-pole).
    let rc = 1.0 / (2.0 * PI * 65.0);
    let dt = 1.0 / rate as f32;
    let a = rc / (rc + dt);
    let (mut prev_x, mut prev_y) = (samples[0], 0.0f32);
    for s in samples.iter_mut() {
        let y = a * (prev_y + *s - prev_x);
        prev_x = *s;
        prev_y = y;
        *s = y;
    }
    // 2. Tame the buzzy upper mids a little with a soft low-pass blend (~7 kHz).
    let rc = 1.0 / (2.0 * PI * 7000.0);
    let b = dt / (rc + dt);
    let mut lp = 0.0f32;
    for s in samples.iter_mut() {
        lp += b * (*s - lp);
        *s = 0.65 * *s + 0.35 * lp;
    }
    // 3. Level to about -18 dBFS RMS (speech only), then keep peaks under -1.5 dBFS.
    let voiced: Vec<f32> = samples.iter().copied().filter(|s| s.abs() > 0.01).collect();
    if voiced.is_empty() {
        return;
    }
    let rms = (voiced.iter().map(|s| s * s).sum::<f32>() / voiced.len() as f32).sqrt();
    let target_rms = 10f32.powf(-18.0 / 20.0);
    let mut gain = target_rms / rms.max(1e-4);
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let ceiling = 10f32.powf(-1.5 / 20.0);
    if peak * gain > ceiling {
        gain = ceiling / peak.max(1e-6);
    }
    for s in samples.iter_mut() {
        *s *= gain;
    }
}

/// A soft, two-drop "bloop" played when AQUA appears. Synthesized, so there is
/// no audio asset to ship: two sine bubbles gliding upward with quick decay.
pub fn chime(rate: u32) -> Vec<f32> {
    let mut out = silence(rate, 0.42);
    let mut drop_at = |start: f32, f0: f32, f1: f32, len: f32, amp: f32| {
        let s0 = (start * rate as f32) as usize;
        let n = (len * rate as f32) as usize;
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let f = f0 + (f1 - f0) * t.powf(0.6);
            phase += 2.0 * PI * f / rate as f32;
            let attack = (i as f32 / (0.004 * rate as f32)).min(1.0);
            let env = attack * (-5.5 * t).exp();
            if let Some(o) = out.get_mut(s0 + i) {
                *o += amp * env * (phase.sin() + 0.18 * (2.0 * phase).sin());
            }
        }
    };
    drop_at(0.00, 520.0, 880.0, 0.16, 0.30);
    drop_at(0.13, 700.0, 1180.0, 0.20, 0.22);
    out
}

/// Play mono samples at `gain` (0..1 linear) on AQUA's own audio session.
/// `cancelled` is polled while playing so newer speech can cut this one off.
pub fn play(samples: Vec<f32>, rate: u32, gain: f32, cancelled: impl Fn() -> bool) -> Result<(), String> {
    if samples.is_empty() {
        return Ok(());
    }
    let (_stream, handle) =
        rodio::OutputStream::try_default().map_err(|e| format!("no audio output: {e}"))?;
    let sink = rodio::Sink::try_new(&handle).map_err(|e| format!("audio sink: {e}"))?;
    sink.set_volume(gain.clamp(0.0, 1.0));
    sink.append(rodio::buffer::SamplesBuffer::new(1, rate, samples));
    while !sink.empty() {
        if cancelled() {
            sink.stop();
            break;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    // Let the device drain the last buffer before the stream is dropped.
    std::thread::sleep(Duration::from_millis(120));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav16(samples: &[i16], rate: u32) -> Vec<u8> {
        let mut v = Vec::new();
        let data_len = (samples.len() * 2) as u32;
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data_len).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&(rate * 2).to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            v.extend_from_slice(&s.to_le_bytes());
        }
        v
    }

    #[test]
    fn parses_pcm16() {
        let pcm = parse_wav(&wav16(&[0, 16384, -16384], 22050)).unwrap();
        assert_eq!(pcm.rate, 22050);
        assert_eq!(pcm.samples.len(), 3);
        assert!((pcm.samples[1] - 0.5).abs() < 1e-3);
    }

    #[test]
    fn polish_levels_and_limits() {
        let rate = 22050;
        let mut s: Vec<f32> = (0..rate).map(|i| 0.9 * (i as f32 * 0.05).sin()).collect();
        polish(&mut s, rate);
        let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak <= 0.85, "peak {peak}");
    }

    #[test]
    fn tail_trim_keeps_start() {
        let mut s = vec![0.0; 100];
        s.extend(vec![0.5; 100]);
        s.extend(vec![0.0; 5000]);
        trim_tail(&mut s, 22050);
        assert!(s.len() < 1600);
        assert_eq!(s[0], 0.0);
    }
}
