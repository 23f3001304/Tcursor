use super::{Order, Speaker, Spoken, Voice};
use crate::make::watch::Watch;
use crate::ports::voice::VoicePort;

const MAKER: &str = "Microsoft ";

// The voices that come with the system: always there, free, and exact about when they say what.
pub struct System(Box<dyn VoicePort>);

impl System {
    pub fn new() -> Self {
        #[cfg(test)]
        if std::env::var_os("TCURSOR_REAL_VOICE").is_none() {
            return Self(Box::new(crate::ports::voice::fake::FakeVoice));
        }
        Self(crate::platform::voice())
    }
}

impl Speaker for System {
    fn name(&self) -> &'static str {
        "Windows"
    }

    fn voices(&self) -> Result<Vec<Voice>, String> {
        let all = self.0.voices().into_iter();
        Ok(all
            .map(|v| Voice {
                name: v.name.trim_start_matches(MAKER).into(),
                about: if v.woman { "Woman" } else { "Man" }.into(),
                language: v.language,
            })
            .collect())
    }

    fn paced(&self) -> bool {
        true
    }

    fn say(&self, o: &Order, w: &Watch) -> Result<Vec<Spoken>, String> {
        let known = self.0.voices().into_iter().map(|v| v.name);
        let own = known.filter(|n| n.trim_start_matches(MAKER) == o.voice.name);
        let own = own.last().unwrap_or_default();
        let count = o.lines.len() as f32;
        let all = o.lines.iter().enumerate();
        all.map(|(i, line)| {
            w.check()?;
            w.say("Speaking", i as f32 / count);
            self.0.say(line, &own, o.of.pace)
        })
        .collect()
    }
}
