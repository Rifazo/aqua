//! Windows speech (Windows.Media.SpeechSynthesis). Used when Piper is missing
//! or fails, or when the user picks a Windows voice. Includes the OneCore and
//! any installed natural voices. Audio is rendered to memory and played
//! through AQUA's own audio session, so the same gain control applies.

use super::audio::{self, Pcm};
use windows::core::HSTRING;
use windows::Media::SpeechSynthesis::SpeechSynthesizer;
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

#[derive(Debug, Clone)]
pub struct WinVoice {
    pub id: String,
    pub name: String,
    pub language: String,
}

pub fn ensure_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn voices() -> Vec<WinVoice> {
    ensure_com();
    let list = || -> windows::core::Result<Vec<WinVoice>> {
        let mut out = Vec::new();
        for v in SpeechSynthesizer::AllVoices()? {
            out.push(WinVoice {
                id: v.Id()?.to_string(),
                name: v.DisplayName()?.to_string(),
                language: v.Language()?.to_string(),
            });
        }
        Ok(out)
    };
    list().unwrap_or_else(|e| {
        log::warn!("windows voices unavailable: {e}");
        Vec::new()
    })
}

/// Pick the best default: a natural English voice if one is installed.
pub fn preferred_voice(all: &[WinVoice]) -> Option<&WinVoice> {
    let en = |v: &&WinVoice| v.language.to_lowercase().starts_with("en");
    all.iter()
        .filter(en)
        .find(|v| v.name.to_lowercase().contains("natural"))
        .or_else(|| all.iter().filter(en).find(|v| v.name.contains("Guy") || v.name.contains("Aria")))
        .or_else(|| all.iter().find(en))
}

pub fn synth(text: &str, voice_id: Option<&str>, rate: f32) -> Result<Pcm, String> {
    ensure_com();
    let run = || -> windows::core::Result<Vec<u8>> {
        let synth = SpeechSynthesizer::new()?;
        if let Some(id) = voice_id {
            for v in SpeechSynthesizer::AllVoices()? {
                if v.Id()?.to_string() == id {
                    synth.SetVoice(&v)?;
                    break;
                }
            }
        }
        if let Ok(opts) = synth.Options() {
            let _ = opts.SetSpeakingRate(rate.clamp(0.7, 1.4) as f64);
        }
        let stream = synth.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.get()?;
        let size = stream.Size()? as u32;
        let input = stream.GetInputStreamAt(0)?;
        let reader = DataReader::CreateDataReader(&input)?;
        reader.LoadAsync(size)?.get()?;
        let mut buf = vec![0u8; size as usize];
        reader.ReadBytes(&mut buf)?;
        Ok(buf)
    };
    let bytes = run().map_err(|e| format!("windows speech failed: {e}"))?;
    let mut pcm = audio::parse_wav(&bytes)?;
    audio::trim_tail(&mut pcm.samples, pcm.rate);
    Ok(pcm)
}
