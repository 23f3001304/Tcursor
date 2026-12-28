use super::chord::Chord;
use super::Key;
use crate::sound::dsp::chance::Chance;

// One note of a tune: the bar, the beat in it, how many beats it is held, its pitch, and how loud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sung {
    pub bar: usize,
    pub beat: f32,
    pub beats: f32,
    pub note: i32,
    pub loud: f32,
}

// A thought of two bars: when its notes come, in sixteenths, and how far each lies from the first, in steps
// of the scale.
#[derive(Clone, Debug)]
struct Thought {
    at: Vec<(usize, usize, f32)>,
    way: Vec<i32>,
}

const STEPS: usize = 32;
const FARTHEST: i32 = 5;

fn thought(rhythm: &str, c: &mut Chance) -> Thought {
    let signs: Vec<char> = rhythm.chars().filter(|c| !c.is_whitespace()).collect();
    let mut at = Vec::new();
    for (i, s) in signs.iter().enumerate().take(STEPS) {
        let Some(loud) = s.to_digit(10) else { continue };
        let held = signs[i + 1..].iter().take_while(|s| **s == '-').count();
        at.push((i, held + 1, loud as f32 / 9.0));
    }
    let mut way = vec![0];
    let mut to: i32 = if c.often(0.5) { 1 } else { -1 };
    for k in 1..at.len() {
        let last = way[k - 1];
        // Mostly the next step, sometimes a small leap, and after a leap back the other way.
        let by = match c.unit() {
            r if r < 0.1 && k > 1 && last != way[k - 2] => 0,
            r if r < 0.7 => 1,
            r if r < 0.92 => 2,
            _ => 3,
        };
        if by > 1 || c.often(0.3) {
            to = -to;
        }
        if (last + by * to).abs() > FARTHEST {
            to = -to;
        }
        way.push(last + by * to);
    }
    Thought { at, way }
}

pub struct Singer {
    pub key: Key,
    pub low: i32,
    pub high: i32,
}

impl Singer {
    // The note of the chord nearest to `want`, inside the range and never `not`.
    fn on(&self, chord: &Chord, want: i32, not: Option<i32>) -> i32 {
        (self.low..=self.high)
            .filter(|n| chord.has(n - self.key.root) && Some(*n) != not)
            .min_by_key(|n| (n - want).abs())
            .unwrap_or(want)
    }

    // Sings a thought over the chords of its bars. Long and heavy notes stand on the chord, the ones between are
    // steps of the scale that lead there.
    fn sing(
        &self,
        t: &Thought,
        bar: usize,
        chords: &[Chord],
        from: i32,
        last: bool,
        out: &mut Vec<Sung>,
    ) {
        let Some(first) = chords.get(bar) else { return };
        let start = self.on(first, from, None);
        let mut before = None;
        for (k, (&(at, held, loud), by)) in t.at.iter().zip(&t.way).enumerate() {
            let here = bar + at / 16;
            let Some(chord) = chords.get(here) else {
                return;
            };
            let want = self.key.step(self.key.down_to(start), *by);
            let heavy = at % 8 == 0 || held >= 4 || k + 1 == t.at.len();
            let not = before.filter(|_| k > 0 && t.way[k - 1] != *by);
            let mut note = if heavy {
                self.on(chord, want, not)
            } else {
                self.key.down_to(want)
            };
            // A half tone above a note of the chord rubs against it.
            let above = |n: i32| !chord.has(n - self.key.root) && chord.has(n - 1 - self.key.root);
            if !heavy && above(note) {
                note -= 1;
            }
            while note > self.high {
                note -= 12;
            }
            before = Some(note);
            let ends = last && k + 1 == t.at.len();
            out.push(Sung {
                bar: here,
                beat: (at % 16) as f32 / 4.0,
                beats: held as f32 / 4.0 + if ends { 1.0 } else { 0.0 },
                note,
                loud,
            });
        }
    }

    // Where a tune that came to `from` ends over the last chord: on its ground note, third or fifth.
    pub fn rest(&self, chord: &Chord, from: i32) -> i32 {
        let still = |n: &i32| {
            let above = (n - self.key.root - chord.root).rem_euclid(12);
            matches!(above, 0 | 3 | 4 | 7)
        };
        let all = (self.low..=self.high).filter(|n| chord.has(n - self.key.root));
        all.filter(still)
            .min_by_key(|n| (n - from).abs())
            .unwrap_or(from)
    }

    // A tune over all bars, in lines of eight: a thought, the same again on the next chords, the thought once
    // more, and an answer that comes to rest. The ear likes what it has heard before.
    pub fn tune(&self, chords: &[Chord], rhythms: &[&str], c: &mut Chance) -> Vec<Sung> {
        let first = thought(rhythms[c.below(rhythms.len())], c);
        let answer = thought(rhythms[c.below(rhythms.len())], c);
        let middle = (self.low + self.high) / 2;
        let mut out = Vec::new();
        for bar in (0..chords.len()).step_by(2) {
            match bar % 8 {
                0 | 4 => self.sing(&first, bar, chords, middle, false, &mut out),
                2 => self.sing(&first, bar, chords, middle + 2, false, &mut out),
                _ => self.sing(&answer, bar, chords, middle - 1, true, &mut out),
            }
        }
        out
    }
}
