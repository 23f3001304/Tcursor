use crate::sound::dsp::chance::Chance;
use crate::sound::music::plan::{Part, Way};
use crate::sound::music::style::Style;
use crate::sound::music::theory::chord::{row, Chord};
use crate::sound::music::theory::Key;

// What is played over the way of a piece: a chord for each bar, and the one it comes home to.
#[derive(Clone, Debug)]
pub struct Score {
    pub key: Key,
    pub chords: Vec<Chord>,
    // A chord begins in this bar.
    pub new: Vec<bool>,
    pub last: Chord,
}

// The notes of a key are also those of its relative, so a style in minor can follow a wish for a major key.
pub fn home(style: &Style, wish: Option<Key>, c: &mut Chance) -> Key {
    let own = Key {
        root: style.homes[c.below(style.homes.len())],
        minor: style.minor,
    };
    match wish {
        None => own,
        Some(k) if k.minor == style.minor => k,
        Some(k) => Key {
            root: (k.root + if k.minor { 3 } else { 9 }).rem_euclid(12),
            minor: style.minor,
        },
    }
}

impl Score {
    pub fn write(style: &Style, way: &Way, key: Key, c: &mut Chance) -> Score {
        let main = row(style.main[c.below(style.main.len())]);
        let other = row(style.other[c.below(style.other.len())]);
        let close = row(style.close);
        let n = way.bars.len();
        let mut chords = Vec::with_capacity(n);
        let mut new = Vec::with_capacity(n);
        for b in &way.bars {
            let from = if matches!(b.part, Part::Break | Part::Build) {
                &other
            } else {
                &main
            };
            chords.push(from[b.into / style.bars % from.len()].clone());
            new.push(b.into % style.bars == 0);
        }
        // The last bars lead home, one chord each, whatever the row was about to do.
        let lead = &close[..close.len() - 1];
        let k = lead.len().min(n.saturating_sub(1));
        for (i, chord) in lead[lead.len() - k..].iter().enumerate() {
            chords[n - k + i] = chord.clone();
            new[n - k + i] = true;
        }
        Score {
            key,
            chords,
            new,
            last: close[close.len() - 1].clone(),
        }
    }

    // How many bars the chord of bar `i` still sounds, itself included.
    pub fn held(&self, i: usize) -> usize {
        1 + self.new[i + 1..].iter().take_while(|n| !**n).count()
    }
}
