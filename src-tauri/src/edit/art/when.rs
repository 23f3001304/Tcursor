use super::num::Num;
use super::part::moves::Move;
use super::part::Part;
use super::Art;
use serde::{Deserialize, Serialize};

// Words of the narration that a moment waits for: which time they are said while the drawing stands, and how many
// seconds after they begin.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub say: String,
    pub nth: usize,
    pub off: f32,
}

// A moment of a drawing in seconds. With a cue the seconds follow the narration: they are worked out again when it
// is said anew or moved.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(try_from = "Raw", into = "Raw")]
pub struct When {
    pub secs: f32,
    pub cue: Option<Cue>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Raw {
    Secs(f32),
    Says(String),
}

impl Cue {
    // As in "three clicks", "clicks #2" and "clicks #2 +0.3".
    fn read(text: &str) -> Option<Self> {
        let mut own: Vec<&str> = text.split_whitespace().collect();
        let mut last = |sign: &[char]| {
            let part = own.last().filter(|p| p.starts_with(sign))?;
            let number: f32 = part.trim_start_matches('#').parse().ok()?;
            own.pop();
            Some(number)
        };
        let off = last(&['+', '-']).unwrap_or(0.0);
        let nth = last(&['#']).unwrap_or(1.0).max(1.0) as usize;
        let say = own.join(" ");
        let fine = off.is_finite() && say.chars().any(char::is_alphanumeric);
        fine.then_some(Self { say, nth, off })
    }
}

impl std::fmt::Display for Cue {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.say)?;
        if self.nth > 1 {
            write!(f, " #{}", self.nth)?;
        }
        if self.off != 0.0 {
            write!(f, " {:+}", self.off)?;
        }
        Ok(())
    }
}

impl TryFrom<Raw> for When {
    type Error = String;

    // The seconds that were worked out last stand behind the words, as in "clicks = 2.4".
    fn try_from(r: Raw) -> Result<Self, String> {
        let text = match r {
            Raw::Secs(secs) => return Ok(secs.into()),
            Raw::Says(text) => text,
        };
        let (own, secs) = match text.rsplit_once('=') {
            Some((own, secs)) => (own, secs.trim().parse().ok()),
            None => (text.as_str(), Some(0.0)),
        };
        let read = Cue::read(own).zip(secs.filter(|s: &f32| s.is_finite()));
        let (cue, secs) = read.ok_or_else(|| {
            format!("\"{text}\" is no moment. Write seconds, or words of the narration such as \"three clicks\"")
        })?;
        Ok(Self {
            secs,
            cue: Some(cue),
        })
    }
}

impl From<When> for Raw {
    fn from(w: When) -> Raw {
        match w.cue {
            Some(cue) => Raw::Says(format!("{cue} = {}", w.secs)),
            None => Raw::Secs(w.secs),
        }
    }
}

impl From<f32> for When {
    fn from(secs: f32) -> When {
        When { secs, cue: None }
    }
}

impl When {
    pub fn tidy(&mut self, lo: f32, hi: f32) {
        self.secs = match self.secs.is_finite() {
            true => self.secs.clamp(lo, hi),
            false => lo,
        };
    }
}

// Called with every moment, and for a part that leaves with how many seconds it needs to be gone.
type Each<'a> = &'a mut dyn FnMut(&mut When, Option<f32>);

fn moves(come: &mut Option<Move>, go: &mut Option<Move>, each: Each) {
    if let Some(m) = come {
        each(&mut m.at, None);
    }
    if let Some(m) = go {
        each(&mut m.at, Some(m.secs));
    }
}

fn within(p: &mut Part, each: Each) {
    moves(&mut p.come, &mut p.go, each);
    if let Some(s) = &mut p.letters.star {
        each(&mut s.at, None);
    }
    p.shown.marks.iter_mut().for_each(|m| each(&mut m.at, None));
    for (_, n, ..) in p.numbers() {
        if let Num::Keys(keys) = n {
            keys.iter_mut().for_each(|k| each(&mut k.at, None));
        }
    }
    p.parts.iter_mut().for_each(|p| within(p, each));
    // A drawing in this one counts from when its part comes, but the narration counts from the outer one.
    let late = p.come.as_ref().map_or(0.0, |m| m.at.secs);
    if let Some(art) = &mut p.art {
        art.whens(&mut |w, leaves| {
            let by = match w.cue.is_some() && leaves.is_none() {
                true => late,
                false => 0.0,
            };
            w.secs += by;
            each(w, leaves);
            w.secs -= by;
        });
    }
}

impl Art {
    // Every moment of it, those of its parts too.
    pub fn whens(&mut self, each: Each) {
        moves(&mut self.come, &mut self.go, each);
        self.view.iter_mut().for_each(|s| each(&mut s.at, None));
        for n in self.beats.values_mut() {
            if let Num::Keys(keys) = n {
                keys.iter_mut().for_each(|k| each(&mut k.at, None));
            }
        }
        self.parts.iter_mut().for_each(|p| within(p, each));
    }
}

#[cfg(test)]
#[path = "when_tests.rs"]
mod tests;
