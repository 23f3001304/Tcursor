// A voice that comes with the system.
#[derive(Clone, Debug, PartialEq)]
pub struct SystemVoice {
    pub name: String,
    // As in "en-US".
    pub language: String,
    pub woman: bool,
}

// What it said: a WAV file, and for each word the letter it begins with, counted from 0, and the millisecond.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spoken {
    pub wav: Vec<u8>,
    pub marks: Vec<(usize, u32)>,
}

// The voices of the system. INVARIANT: they write what they say into memory and never play it.
pub trait VoicePort: Send + Sync {
    fn voices(&self) -> Vec<SystemVoice>;
    // `pace` is 1 for as fast as the voice speaks by itself.
    fn say(&self, text: &str, voice: &str, pace: f32) -> Result<Spoken, String>;
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;

    // Two voices that hum: a tone for each word, longer for a longer word, with a rest after a comma.
    pub struct FakeVoice;

    pub const RATE: u32 = 16_000;

    pub fn wav(x: &[f32], rate: u32) -> Vec<u8> {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut to = std::io::Cursor::new(Vec::new());
        let mut w = hound::WavWriter::new(&mut to, spec).unwrap();
        for v in x {
            w.write_sample((v * 32_767.0) as i16).unwrap();
        }
        w.finalize().unwrap();
        to.into_inner()
    }

    // The hum of a text and when each word begins, in samples.
    pub fn hum(text: &str, rate: u32, pace: f32) -> (Vec<f32>, Vec<(usize, usize)>) {
        let secs = |s: f32| (s / pace * rate as f32) as usize;
        let mut x = vec![0.0; secs(0.12)];
        let mut marks = Vec::new();
        let mut at = 0;
        for word in text.split(' ') {
            marks.push((at, x.len()));
            let long = secs(0.1 + 0.05 * word.chars().count() as f32);
            let tone = |i: usize| {
                let edge = (i.min(long - i) as f32 / secs(0.01) as f32).min(1.0);
                (i as f32 / rate as f32 * 180.0 * std::f32::consts::TAU).sin() * 0.2 * edge
            };
            x.extend((0..long).map(tone));
            let rest = if word.ends_with([',', '.', ':']) {
                0.3
            } else {
                0.02
            };
            x.extend(vec![0.0; secs(rest)]);
            at += word.chars().count() + 1;
        }
        x.extend(vec![0.0; secs(0.4)]);
        (x, marks)
    }

    impl VoicePort for FakeVoice {
        fn voices(&self) -> Vec<SystemVoice> {
            let one = |name: &str, language: &str, woman| SystemVoice {
                name: format!("Microsoft {name}"),
                language: language.into(),
                woman,
            };
            vec![one("Ada", "en-US", true), one("Otto", "de-DE", false)]
        }

        fn say(&self, text: &str, voice: &str, pace: f32) -> Result<Spoken, String> {
            assert!(self.voices().iter().any(|v| v.name == voice), "{voice}");
            let (x, marks) = hum(text, RATE, pace);
            let ms = |n: usize| (n as u64 * 1000 / RATE as u64) as u32;
            Ok(Spoken {
                wav: wav(&x, RATE),
                marks: marks.into_iter().map(|(at, n)| (at, ms(n))).collect(),
            })
        }
    }
}
