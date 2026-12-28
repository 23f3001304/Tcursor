use crate::ports::voice::{Spoken, SystemVoice, VoicePort};
use wgc_windows::core::{Interface, Result, HSTRING};
use wgc_windows::Media::Core::SpeechCue;
use wgc_windows::Media::SpeechSynthesis::{SpeechAppendedSilence, SpeechSynthesizer, VoiceGender};
use wgc_windows::Storage::Streams::DataReader;

// The voices that come with Windows, for the languages this computer has.
pub struct Win32Voice;

const TICKS_A_MS: i64 = 10_000;

fn voices() -> Result<Vec<SystemVoice>> {
    let mut out = Vec::new();
    for v in SpeechSynthesizer::AllVoices()? {
        out.push(SystemVoice {
            name: v.DisplayName()?.to_string(),
            language: v.Language()?.to_string(),
            woman: v.Gender()? == VoiceGender::Female,
        });
    }
    Ok(out)
}

// Windows counts letters in steps of 16 bits.
fn letters(text: &str, steps: usize) -> usize {
    let mut left = steps;
    let before = text.chars().take_while(|c| {
        let own = c.len_utf16();
        let in_front = left >= own;
        left = left.saturating_sub(own);
        in_front
    });
    before.count()
}

fn say(text: &str, voice: &str, pace: f32) -> Result<Spoken> {
    let mouth = SpeechSynthesizer::new()?;
    for v in SpeechSynthesizer::AllVoices()? {
        if v.DisplayName()?.to_string() == voice {
            mouth.SetVoice(&v)?;
        }
    }
    let how = mouth.Options()?;
    how.SetIncludeWordBoundaryMetadata(true)?;
    how.SetSpeakingRate(pace as f64)?;
    how.SetAppendedSilence(SpeechAppendedSilence::Min)?;
    let said = mouth
        .SynthesizeTextToStreamAsync(&HSTRING::from(text))?
        .get()?;
    let long = said.Size()? as u32;
    let reader = DataReader::CreateDataReader(&said.GetInputStreamAt(0)?)?;
    reader.LoadAsync(long)?.get()?;
    let mut wav = vec![0u8; long as usize];
    reader.ReadBytes(&mut wav)?;
    let mut marks = Vec::new();
    for track in said.TimedMetadataTracks()? {
        for cue in track.Cues()? {
            let cue: SpeechCue = cue.cast()?;
            let at = cue.StartPositionInInput()?.Value()?.max(0) as usize;
            let ms = cue.StartTime()?.Duration / TICKS_A_MS;
            marks.push((letters(text, at), ms.max(0) as u32));
        }
    }
    Ok(Spoken { wav, marks })
}

impl VoicePort for Win32Voice {
    fn voices(&self) -> Vec<SystemVoice> {
        voices().unwrap_or_default()
    }

    fn say(&self, text: &str, voice: &str, pace: f32) -> std::result::Result<Spoken, String> {
        say(text, voice, pace).map_err(|e| format!("Windows could not say it: {}", e.message()))
    }
}

#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;
