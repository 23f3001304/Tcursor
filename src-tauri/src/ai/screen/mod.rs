pub mod change;
mod find;
pub mod shots;

#[cfg(test)]
pub(crate) mod drawn;

use crate::ai::director::eyes::Frame;
use crate::ports::words::Word;

// A part of a picture: from the left, from the top, wide and high, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const ALL: Area = Area {
    x: 0.0,
    y: 0.0,
    w: 1.0,
    h: 1.0,
};

impl Area {
    pub fn of([x, y, w, h]: [f32; 4]) -> Self {
        Self { x, y, w, h }
    }
    pub fn to(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self {
            x: x0,
            y: y0,
            w: (x1 - x0).max(0.0),
            h: (y1 - y0).max(0.0),
        }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn size(&self) -> f32 {
        self.w * self.h
    }
    pub fn middle(&self) -> [f32; 2] {
        [self.x + self.w / 2.0, self.y + self.h / 2.0]
    }
    pub fn has(&self, x: f32, y: f32) -> bool {
        (self.x..=self.right()).contains(&x) && (self.y..=self.bottom()).contains(&y)
    }
    pub fn meet(&self, o: &Area) -> Area {
        Area::to(
            self.x.max(o.x),
            self.y.max(o.y),
            self.right().min(o.right()),
            self.bottom().min(o.bottom()),
        )
    }
    // The smallest part that holds both.
    pub fn with(&self, o: &Area) -> Area {
        Area::to(
            self.x.min(o.x),
            self.y.min(o.y),
            self.right().max(o.right()),
            self.bottom().max(o.bottom()),
        )
    }
    pub fn grown(&self, by: f32) -> Area {
        Area::to(
            self.x - by,
            self.y - by,
            self.right() + by,
            self.bottom() + by,
        )
    }
    // How much of this lies inside the other one, from 0 to 1.
    pub fn inside(&self, o: &Area) -> f32 {
        self.meet(o).size() / self.size().max(1e-9)
    }
    // How far two parts are the same, from 0 to 1.
    pub fn same(&self, o: &Area) -> f32 {
        let both = self.meet(o).size();
        both / (self.size() + o.size() - both).max(1e-9)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    // A surface of its own: a card, a button, a row, a bar.
    Panel,
    // Something drawn: a chart, a photo, a map.
    Picture,
    // A heading, a paragraph, a label with its figure.
    Words,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub at: Area,
    pub sort: Sort,
    // The words on it, shortened. Empty when nothing is written there.
    pub name: String,
}

// What is on the recorded screen at one moment.
#[derive(Clone, Debug, Default)]
pub struct Screen {
    pub things: Vec<Thing>,
    // Parts where nothing is, largest first: room for words of our own.
    pub plain: Vec<Area>,
}

impl Screen {
    pub fn of(f: &Frame, written: &[Vec<Word>]) -> Self {
        let (panels, pictures) = find::surfaces::surfaces(f);
        let blocks = find::lettering::blocks(written, f.w as f32, f.h as f32, &panels);
        let things = find::things(panels, pictures, blocks);
        let plain = find::plain::plain(f, &things);
        Self { things, plain }
    }

    // The smallest thing at a place.
    pub fn at(&self, x: f32, y: f32) -> Option<&Thing> {
        let here = self.things.iter().filter(|t| t.at.has(x, y));
        here.min_by(|a, b| a.at.size().total_cmp(&b.at.size()))
    }
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
