mod score;
mod sung;

use super::steps::{beat_of, read, Step};
use super::{Event, What};
use crate::sound::dsp::chance::Chance;
use crate::sound::music::plan::{Bar, Way};
use crate::sound::music::style::{Layer, Role, Style};

pub use score::{home, Score};

// Hands are never quite together: this many seconds early or late.
const LOOSE: f32 = 0.005;
// A chord is rolled from low to high by so much for each voice.
const ROLL: f32 = 0.006;
const TAKES: usize = 3;

pub fn level(energy: f32) -> usize {
    (energy > 0.45) as usize + (energy > 0.72) as usize
}

struct Player<'a> {
    style: &'a Style,
    layer: &'a Layer,
    way: &'a Way,
    score: &'a Score,
    c: Chance,
    out: Vec<Event>,
    // The last note of the tune.
    sung: Option<i32>,
}

impl Player<'_> {
    fn plays(&self, i: usize) -> bool {
        let of = self.way.bars.get(i);
        of.is_some_and(|b| b.energy >= self.layer.from && b.energy <= self.layer.to)
    }

    fn note(&mut self, at: f32, note: i32, secs: f32, loud: f32, open: f32) {
        let l = self.layer;
        let off = if at < 0.01 {
            0.0
        } else {
            self.c.within(-LOOSE, LOOSE)
        };
        self.out.push(Event {
            at: (at + off).max(0.0),
            group: l.group,
            what: What::Note {
                voice: l.voice,
                note,
                secs,
                open,
            },
            loud: (loud * self.c.within(0.93, 1.05)).clamp(0.05, 1.0),
            db: l.db,
            pan: l.pan,
            take: self.c.below(TAKES) as u32,
        });
    }

    // Every step of the line that lies in this bar, also when the bar is longer or shorter than four beats.
    fn steps(&self, i: usize) -> Vec<(f32, Step)> {
        let bar = &self.way.bars[i];
        let line = self.layer.steps[level(bar.energy)];
        let mine = read(line, bar.into);
        let mut out = Vec::new();
        for again in 0..(bar.beats / 4.0).ceil() as usize {
            for s in &mine {
                let beat = beat_of(s.at, self.style.swing) + 4.0 * again as f32;
                if beat < bar.beats - 0.01 {
                    out.push((beat, *s));
                }
            }
        }
        out
    }

    fn secs(&self, bar: &Bar, s: &Step, tight: f32) -> f32 {
        (s.held as f32 * 0.25 * bar.beat * tight).max(0.05)
    }

    fn chords(&mut self, voices: &[Vec<i32>]) {
        for i in 0..self.way.bars.len() {
            if !self.plays(i) {
                continue;
            }
            let bar = &self.way.bars[i];
            for (beat, s) in self.steps(i) {
                let (at, secs) = (bar.time(beat), self.secs(bar, &s, 0.92));
                for (k, n) in voices[i].iter().enumerate() {
                    let top = 0.86 + 0.14 * (k + 1 == voices[i].len()) as u8 as f32;
                    self.note(at + ROLL * k as f32, *n, secs, s.loud * top, bar.energy);
                }
            }
        }
    }

    fn each(&mut self, voices: &[Vec<i32>], order: &[usize]) {
        let mut k = 0;
        for i in 0..self.way.bars.len() {
            if !self.plays(i) || voices[i].is_empty() {
                continue;
            }
            let bar = &self.way.bars[i];
            if bar.into % 2 == 0 {
                k = 0;
            }
            let v = &voices[i];
            for (beat, s) in self.steps(i) {
                let at = order[k % order.len()];
                let note = v[at % v.len()] + 12 * (at / v.len()) as i32;
                let secs = self.secs(bar, &s, 0.95);
                self.note(bar.time(beat), note, secs, s.loud, bar.energy);
                k += 1;
            }
        }
    }

    // The bass note of every bar and of the last chord. It goes the short way, and rather low than high.
    fn ground(&self) -> Vec<i32> {
        let choir = self.layer.choir;
        let mut now = choir.low + 4;
        let chords = self.score.chords.iter().chain([&self.score.last]);
        chords
            .map(|c| {
                let first = choir.low + (self.score.key.root + c.bass - choir.low).rem_euclid(12);
                let places = (first..=choir.high).step_by(12);
                now = places
                    .min_by_key(|n| (n - now).abs() * 2 + n - choir.low)
                    .unwrap_or(first);
                now
            })
            .collect()
    }

    fn low(&mut self) {
        let ground = self.ground();
        for i in 0..self.way.bars.len() {
            if !self.plays(i) {
                continue;
            }
            let bar = &self.way.bars[i];
            let (own, next) = (ground[i], ground[i + 1]);
            for (beat, s) in self.steps(i) {
                let note = match s.sign {
                    'o' => own + 12,
                    'f' if self.score.chords[i].has(own + 7 - self.score.key.root) => own + 7,
                    'a' if next != own => {
                        let from = if own < next { -1 } else { 1 };
                        self.score.key.step(self.score.key.down_to(next), from)
                    }
                    _ => own,
                };
                let secs = self.secs(bar, &s, 0.9);
                self.note(bar.time(beat), note, secs, s.loud, bar.energy);
            }
        }
    }

    fn held(&mut self, voices: &[Vec<i32>]) {
        for i in 0..self.way.bars.len() {
            let starts = self.score.new[i] || !self.plays(i.wrapping_sub(1));
            if !self.plays(i) || !starts {
                continue;
            }
            let long = (0..self.score.held(i))
                .take_while(|k| self.plays(i + k))
                .count();
            let (bar, last) = (&self.way.bars[i], &self.way.bars[i + long - 1]);
            let secs = last.end() - bar.at;
            for n in &voices[i] {
                self.note(bar.at, *n, secs, 0.5 + 0.4 * bar.energy, bar.energy);
            }
        }
    }
}

pub fn play(layer: &Layer, style: &Style, way: &Way, score: &Score, c: Chance) -> Vec<Event> {
    let mut p = Player {
        style,
        layer,
        way,
        score,
        c,
        out: Vec::new(),
        sung: None,
    };
    let voices = match layer.role {
        Role::Low | Role::Tune(_) => Vec::new(),
        _ => layer.choir.through(&score.chords, score.key.root),
    };
    match layer.role {
        Role::Chord => p.chords(&voices),
        Role::Each(order) => p.each(&voices, order),
        Role::Low => p.low(),
        Role::Held => p.held(&voices),
        Role::Tune(rhythms) => p.tune(rhythms),
    }
    p.home(voices.last());
    p.out
}
