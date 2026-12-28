use super::stage::{Stage, Touch};
use super::watch::Watch;
use crate::events::track::cursortype::CursorType;
use crate::shoot::eyes::Eyes;
use crate::shoot::film::{Mark, Taken};
use crate::shoot::hand;
use crate::shoot::page::thing::{Sort, Thing};
use crate::shoot::steps::never::{self, May};
use crate::shoot::steps::Step;
use serde::Serialize;

const PER_SEC: f32 = 60.0;
const LONGEST: f32 = 180.0;
// How long nothing may happen until a page counts as at rest.
const STILL: u32 = 15;
const LEAD_IN: f32 = 0.6;
const HOLD: f32 = 1.2;

// Why a demo ended before its end.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Stop {
    // The step it was at, counted from 1. 0 before the first.
    pub step: usize,
    pub why: String,
    // The person can do this part, and the demo can go on afterwards.
    pub person: bool,
    // The person can allow this part.
    pub ask: bool,
}

impl From<String> for Stop {
    fn from(why: String) -> Self {
        Self {
            step: 0,
            person: never::theirs(&why),
            ask: never::allowable(&why),
            why,
        }
    }
}

// What the rehearsal found out about a step, so that filming has nothing left to look for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub name: String,
    pub sort: Sort,
    // The how manieth of that name and sort.
    pub nth: usize,
    // The exact place inside it, in parts of it, when the picture led.
    pub at: Option<[f32; 2]>,
}

// Plays the steps on a stage with a hand, and writes down what the hand did.
pub struct Player<'a> {
    pub(super) stage: &'a mut dyn Stage,
    pub(super) eyes: &'a mut dyn Eyes,
    watch: &'a Watch,
    // Pixels of the film for each point of the picture.
    sharp: f32,
    pub(super) at: [f32; 2],
    pub(super) frames: u64,
    // Rests are this much longer than usual.
    pub calm: f32,
    pub may: May,
    // How much of the time so far was rest, in seconds.
    pub rested: f32,
    pub(super) known: Option<Vec<Kept>>,
    pub kept: Vec<Kept>,
    pub taken: Taken,
}

impl<'a> Player<'a> {
    // Without `known` this is the rehearsal.
    pub fn new(
        stage: &'a mut dyn Stage,
        eyes: &'a mut dyn Eyes,
        watch: &'a Watch,
        sharp: f32,
        known: Option<Vec<Kept>>,
    ) -> Self {
        let [w, h] = stage.size();
        let at = stage.pointer().unwrap_or([w * 0.64, h * 0.82]);
        Self {
            stage,
            eyes,
            watch,
            sharp,
            at,
            frames: 0,
            calm: 1.0,
            may: May::default(),
            rested: 0.0,
            known,
            kept: Vec::new(),
            taken: Taken::default(),
        }
    }

    pub fn secs(&self) -> f32 {
        self.frames as f32 / PER_SEC
    }

    pub(super) fn ms(&self) -> u32 {
        (self.frames as f64 * 1000.0 / f64::from(PER_SEC)).round() as u32
    }

    // One sixtieth of a second. Says whether something is under way.
    pub(super) fn pass(&mut self) -> Result<bool, String> {
        self.watch.check()?;
        if self.secs() > LONGEST {
            return Err("This demo is longer than three minutes. Take fewer steps.".into());
        }
        let pulse = self.stage.pass()?;
        self.frames += 1;
        Ok(pulse.busy)
    }

    pub(super) fn wait(&mut self, secs: f32) -> Result<(), String> {
        for _ in 0..(secs * PER_SEC).round() as u32 {
            self.pass()?;
        }
        Ok(())
    }

    // Time for the eye, which may be longer or shorter.
    pub(super) fn rest(&mut self, secs: f32) -> Result<(), String> {
        self.rested += secs;
        self.wait(secs * self.calm)
    }

    // Until everything that began has come to an end, or this many seconds.
    pub(super) fn settle(&mut self, most: f32) -> Result<(), String> {
        let mut still = 0;
        for _ in 0..(most * PER_SEC) as u32 {
            still = if self.pass()? { 0 } else { still + 1 };
            if still >= STILL {
                break;
            }
        }
        Ok(())
    }

    pub(super) fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String> {
        self.stage.touch(at, how)?;
        self.at = at;
        let px = at.map(|v| v * self.sharp);
        self.taken.touch(self.ms(), px, how);
        Ok(())
    }

    pub(super) fn follow(&mut self, way: Vec<[f32; 2]>) -> Result<(), String> {
        for (n, at) in way.iter().enumerate() {
            self.touch(*at, Touch::Move)?;
            if n % 4 == 3 {
                self.shape()?;
            }
            self.pass()?;
        }
        self.shape()
    }

    pub(super) fn glide(&mut self, to: [f32; 2], small: f32, seed: &str) -> Result<(), String> {
        let way = hand::path(self.at, to, small, seed);
        self.follow(way)
    }

    fn shape(&mut self) -> Result<(), String> {
        let under = self.stage.under(self.at)?;
        self.taken
            .shape(self.ms(), under.map_or(CursorType::Arrow, |t| shape(&t)));
        Ok(())
    }

    pub fn play(&mut self, steps: &[Step]) -> Result<(), Stop> {
        let from = self.at;
        self.touch(from, Touch::Move)?;
        self.shape()?;
        self.rest(LEAD_IN)?;
        for (i, step) in steps.iter().enumerate() {
            let part = i as f32 / steps.len() as f32;
            self.watch.say(&step.say(), part);
            let start_ms = self.ms();
            let done = self.step(i, step);
            let (at, click_ms) = done.map_err(|why| Stop {
                step: i + 1,
                ..Stop::from(why)
            })?;
            let [w, h] = self.stage.size();
            self.taken.marks.push(Mark {
                start_ms,
                end_ms: self.ms(),
                did: step.say(),
                at: at.map(|[x, y, tw, th]| [x / w, y / h, tw / w, th / h]),
                click_ms,
            });
        }
        self.rest(HOLD)?;
        Ok(())
    }
}

fn shape(t: &Thing) -> CursorType {
    match t.pointer.as_str() {
        "pointer" => CursorType::Hand,
        "text" | "vertical-text" => CursorType::IBeam,
        "move" | "grab" | "grabbing" | "all-scroll" => CursorType::Move,
        "ew-resize" | "col-resize" | "e-resize" | "w-resize" => CursorType::ResizeEw,
        "ns-resize" | "row-resize" | "n-resize" | "s-resize" => CursorType::ResizeNs,
        "nwse-resize" | "nw-resize" | "se-resize" => CursorType::ResizeNwse,
        "nesw-resize" | "ne-resize" | "sw-resize" => CursorType::ResizeNesw,
        "wait" | "progress" => CursorType::Busy,
        "auto" if t.sort == Sort::Field => CursorType::IBeam,
        _ => CursorType::Arrow,
    }
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod tests;
