use super::clock::Clock;
use super::films::Films;
use super::opts::Opts;
use super::space::{Pose, P2};
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::edit::words::Words;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub at: P2,
    pub age: f32,
}

// The block of a drawing that ends where this one begins, and how many seconds it lasts.
#[derive(Clone, Copy)]
pub struct Near<'a> {
    pub look: &'a Look,
    pub len: f32,
}

// What a story can look at. Places are in units, from the window's top left.
#[derive(Clone, Copy)]
pub struct Now<'a> {
    pub c: Clock,
    // Nothing to come from at its start, or to go to at its end.
    pub open: (bool, bool),
    // Its last picture is followed by a hard cut, so nothing leaves by itself.
    pub stays: bool,
    pub s: f32,
    pub o: Opts<'a>,
    pub win: P2,
    // The edges of the whole picture: left, top, right, bottom.
    pub room: [f32; 4],
    pub corner: f32,
    pub pointer: P2,
    pub follow: P2,
    pub hits: &'a [Hit],
    // Every click of the block so far, the first one first. Other than `hits` they stay until its end.
    pub clicks: &'a [Hit],
    pub rect: Option<[f32; 4]>,
    pub parts: &'a [[f32; 4]],
    pub words: &'a [Spoken],
    // How much of the height the captions of the block take at the top and at the bottom.
    pub lines: [f32; 2],
    // The recipe of a free text.
    pub free: Option<&'a Words>,
    // The drawing of a graphic.
    pub art: Option<&'a Art>,
    // The drawing that parts of this one go on from, and the one that goes on with parts of this one.
    pub before: Option<Near<'a>>,
    pub next: Option<&'a Art>,
    // What a drawing can show of the recording.
    pub films: Films<'a>,
    // How long a frame is, in seconds.
    pub dt: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spoken {
    pub text: String,
    pub from: f32,
    pub to: f32,
}

impl Now<'_> {
    pub fn mid(&self) -> P2 {
        [self.win[0] / 2.0, self.win[1] / 2.0]
    }

    // The part of the window that is meant: the user's box, or a place around the pointer.
    pub fn part(&self, w: f32, h: f32) -> [f32; 4] {
        self.rect.unwrap_or_else(|| {
            let [x, y] = self.follow;
            let x0 = (x - w / 2.0).clamp(0.0, (self.win[0] - w).max(0.0));
            let y0 = (y - h / 2.0).clamp(0.0, (self.win[1] - h).max(0.0));
            [x0, y0, x0 + w, y0 + h]
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Card {
    pub rect: [f32; 4],
    pub up: f32,
    pub corner: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glass {
    pub at: P2,
    pub on: f32,
    pub size: f32,
}

// What a story says about one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub pose: Option<Pose>,
    pub stand: Option<Pose>,
    pub slab: f32,
    pub sheen: f32,
    pub sheen_at: f32,
    pub back: f32,
    pub dark: f32,
    pub far: f32,
    pub drift: P2,
    pub blur: f32,
    pub p: f32,
    pub a: f32,
    pub b: f32,
    pub deep: f32,
    pub rect: [f32; 4],
    pub on_picture: bool,
    pub corner: f32,
    pub lift: f32,
    pub card: Option<Pose>,
    pub focus: Option<P2>,
    pub tint: [f32; 3],
    pub flip: P2,
    pub pts: Vec<[f32; 4]>,
    pub glass: Option<Glass>,
    pub cards: Vec<Card>,
    pub hits: Option<Vec<Hit>>,
    pub hand: f32,
    pub time: Option<f32>,
    pub sea: Option<P2>,
}

impl Default for State {
    fn default() -> Self {
        State {
            pose: None,
            stand: None,
            slab: 0.0,
            sheen: 0.0,
            sheen_at: 0.0,
            back: 0.0,
            dark: 0.0,
            far: 1.0,
            drift: [0.0; 2],
            blur: 0.0,
            p: 0.0,
            a: 0.0,
            b: 0.0,
            deep: 0.12,
            rect: [0.0, 0.0, 1.0, 1.0],
            on_picture: false,
            corner: 20.0,
            lift: 0.0,
            card: None,
            focus: None,
            tint: [1.0; 3],
            flip: [0.0; 2],
            pts: Vec::new(),
            glass: None,
            cards: Vec::new(),
            hits: None,
            hand: 1.0,
            time: None,
            sea: None,
        }
    }
}
