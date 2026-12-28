use crate::edit::art::num::{Key, Num, ALONG, NAMES};
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::edit::art::{Art, Tone, OF_ROW};
use crate::edit::words::motion::Ease;
use crate::export::looks::core::films::Films;
use crate::export::looks::core::formula::known;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::free::act::ease::ease;
use crate::export::looks::ink::kit::rnd;

// Everything a part can know about this moment and about which copy it is.
#[derive(Clone, Copy)]
pub struct Live<'a> {
    pub art: &'a Art,
    pub t: f32,
    pub len: f32,
    // How far the part has come in.
    pub p: f32,
    // How far its bars have grown and its numbers have counted, from 0 to 1.
    pub grown: f32,
    pub i: usize,
    pub n: usize,
    pub j: usize,
    pub chance: f32,
    pub row: Option<&'a Row>,
    pub most: f32,
    pub sum: f32,
    // How many drawings this one lies in.
    pub deep: u8,
    pub films: Films<'a>,
    // How far from the middle of the frame this moment is, in seconds: a page that moves is drawn twice.
    pub aside: f32,
}

fn led(keys: &[Key], t: f32, len: f32) -> f32 {
    let at = |k: &Key| {
        if k.at.secs < 0.0 {
            len + k.at.secs
        } else {
            k.at.secs
        }
    };
    let Some(first) = keys.first() else {
        return 0.0;
    };
    let mut was = (at(first), first.to);
    if t <= was.0 {
        return was.1;
    }
    for k in &keys[1..] {
        let next = at(k).max(was.0);
        if t < next {
            return mix(was.1, k.to, ease(k.ease, (t - was.0) / (next - was.0)));
        }
        was = (next, k.to);
    }
    was.1
}

impl<'a> Live<'a> {
    pub fn of(art: &'a Art, t: f32, len: f32) -> Live<'a> {
        Live {
            art,
            t,
            len,
            p: 1.0,
            grown: 1.0,
            i: 0,
            n: 1,
            j: 0,
            chance: 0.5,
            row: None,
            most: 0.0,
            sum: 0.0,
            deep: 0,
            films: Films::default(),
            aside: 0.0,
        }
    }

    // The middle of the frame, for what is slow to draw and must not be drawn twice.
    pub fn still(&self) -> Live<'a> {
        Live {
            t: self.t - self.aside,
            aside: 0.0,
            ..*self
        }
    }

    // The same for one of several copies.
    pub fn copy(&self, i: usize, rows: &'a [Row], n: usize) -> Live<'a> {
        let (most, sum) = rows
            .iter()
            .fold((0.0f32, 0.0), |(m, s), r| (m.max(r.value), s + r.value));
        Live {
            i,
            n,
            j: self.i,
            chance: rnd(i + 1, 3.0 + self.i as f32 * 1.7),
            row: rows.get(i).or(self.row),
            most: if rows.is_empty() { self.most } else { most },
            sum: if rows.is_empty() { self.sum } else { sum },
            ..*self
        }
    }

    // What the names of a formula stand for, in the order of `NAMES`.
    pub fn values(&self) -> [f32; NAMES.len()] {
        [
            self.t,
            (self.len - self.t).max(0.0),
            self.len,
            self.p,
            1.0 - (1.0 - self.grown).powi(3),
            self.i as f32,
            self.n as f32,
            self.chance,
            self.j as f32,
            self.row.map_or(0.0, |r| r.value),
            self.row.map_or(0.0, |r| r.at(1)),
            self.row.map_or(0.0, |r| r.at(2)),
            self.most,
            self.sum,
        ]
    }

    pub fn say(&self, formula: &str) -> f32 {
        known(formula, NAMES).map_or(0.0, |f| f.eval(&self.values()))
    }

    pub fn num(&self, n: &Num) -> f32 {
        match n {
            Num::Is(v) => *v,
            Num::Says(f) => self.say(f),
            Num::Keys(k) => led(k, self.t, self.len),
        }
    }

    // The same at a place along a line or a text, from 0 to 1.
    pub fn along(&self, n: &Num, u: f32) -> f32 {
        let Num::Says(f) = n else {
            return self.num(n);
        };
        let mut v = [u; ALONG.len()];
        v[..NAMES.len()].copy_from_slice(&self.values());
        known(f, ALONG).map_or(0.0, |f| f.eval(&v))
    }

    pub fn or(&self, n: &Option<Num>, usual: f32) -> f32 {
        n.as_ref().map_or(usual, |n| self.num(n))
    }

    // The picture of a part, where "row" is the one of this copy's row.
    pub fn asset<'b>(&'b self, p: &'b Part) -> &'b str {
        match p.asset.as_str() {
            OF_ROW => self.row.map_or("", |r| r.asset.as_str()),
            own => own,
        }
    }

    // A colour as it is said, where "row" is the one of this copy's row.
    pub fn tone(&self, said: &str) -> Option<Tone> {
        let (name, much) = said.split_once('/').unwrap_or((said, "1"));
        if name.trim() != "row" {
            return self.art.tone(said);
        }
        let own = self.row.map_or("", |r| r.tone.as_str());
        let own = if own.is_empty() { "accent" } else { own };
        let (tone, alpha) = self.art.tone(own)?;
        Some((tone, alpha * much.parse::<f32>().unwrap_or(1.0)))
    }

    pub fn ink(&self, said: &str) -> [f32; 3] {
        self.tone(said).map_or([0.5; 3], |t| t.0)
    }
}

fn usual(how: How) -> Ease {
    match how {
        How::Fade | How::None | How::Type => Ease::Even,
        How::Draw | How::Wipe | How::Soft => Ease::Smooth,
        How::Pop => Ease::Over,
        _ => Ease::Out,
    }
}

// How far a part is in, with and without its ease. `late` is how much later than its neighbours it sets off.
pub fn coming(m: &Move, t: f32, late: f32) -> (f32, f32) {
    let q = ((t - m.at.secs - late) / m.secs.max(1e-3)).clamp(0.0, 1.0);
    (ease(m.ease.unwrap_or(usual(m.how)), q), q)
}

// The same for leaving: 1 while it is all there, 0 when it is gone.
pub fn leaving(m: &Move, left: f32, late: f32) -> f32 {
    let q = ((left - m.at.secs - late) / m.secs.max(1e-3)).clamp(0.0, 1.0);
    let way = match m.ease.unwrap_or(usual(m.how)) {
        // What came with a swing leaves without one.
        Ease::Over | Ease::Spring | Ease::Bounce => Ease::Out,
        e => e,
    };
    ease(way, q)
}
