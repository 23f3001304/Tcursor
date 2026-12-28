mod along;
pub mod come;

use crate::edit::art::num::{Num, ALONG, BEATS_DEEP, MAX_BEATS, NAMES};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::edit::art::{Art, Tone, OF_ROW};
use crate::export::looks::core::films::Films;
use crate::export::looks::core::formula::{drawn, Table};
use crate::export::looks::ink::kit::rnd;
use along::Values;
use come::led;

// Everything a part can know about this moment and about which copy it is.
// A part on its way from another one: how round its corners are by now, how much of its glow there is, and how dark
// its shadow is.
#[derive(Clone, Copy)]
pub struct OnWay {
    pub round: f32,
    pub lit: f32,
    pub shade: f32,
}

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
    // The colour of a row that has none.
    pub bare: &'a str,
    pub most: f32,
    pub sum: f32,
    // The table that formulas read.
    pub table: &'a [Row],
    // The numbers the drawing has named, and what stands for these names.
    pub beats: [f32; MAX_BEATS],
    pub which: u64,
    // How many drawings this one lies in.
    pub deep: u8,
    pub films: Films<'a>,
    // How far from the middle of the frame this moment is, in seconds: a page that moves is drawn twice.
    pub aside: f32,
    // `p` and `grown` in the middle of the frame.
    pub midst: [f32; 2],
    pub on_way: Option<OnWay>,
}

fn named(art: &Art) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in art.beats.keys().flat_map(|k| k.bytes().chain([0])) {
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h << 1
}

impl<'a> Live<'a> {
    pub fn of(art: &'a Art, t: f32, len: f32) -> Live<'a> {
        let mut own = Live::before(art, t, len);
        if art.beats.is_empty() {
            return own;
        }
        own.which = named(art);
        // One that builds on another one is right as soon as that is.
        for _ in 0..BEATS_DEEP {
            let was = own.beats;
            for (i, n) in art.beats.values().enumerate().take(MAX_BEATS) {
                own.beats[i] = own.num(n);
            }
            if own.beats == was {
                break;
            }
        }
        own
    }

    pub fn round(&self, p: &Part) -> f32 {
        let own = || self.or(&p.round, 0.0);
        self.on_way.map_or_else(own, |w| w.round)
    }

    pub fn lit(&self) -> f32 {
        self.on_way.map_or(1.0, |w| w.lit)
    }

    pub fn shade(&self, p: &Part) -> f32 {
        self.on_way.map_or(p.shade, |w| w.shade)
    }

    // The same at another moment.
    pub fn at(&self, t: f32) -> Live<'a> {
        let beats = Live::of(self.art, t, self.len).beats;
        Live { t, beats, ..*self }
    }

    fn before(art: &'a Art, t: f32, len: f32) -> Live<'a> {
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
            bare: "accent",
            most: 0.0,
            sum: 0.0,
            table: art.table(""),
            beats: [0.0; MAX_BEATS],
            which: 0,
            deep: 0,
            films: Films::default(),
            aside: 0.0,
            midst: [1.0; 2],
            on_way: None,
        }
    }

    // The middle of the frame, for what is slow to draw and must not be drawn twice.
    pub fn still(&self) -> Live<'a> {
        if self.aside == 0.0 {
            return *self;
        }
        let [p, grown] = self.midst;
        Live {
            aside: 0.0,
            p,
            grown,
            ..self.at(self.t - self.aside)
        }
    }

    // The same for a part that names the table it reads.
    pub fn reads(&self, p: &Part) -> Live<'a> {
        let table = match p.data.is_empty() {
            true => self.table,
            false => self.art.table(&p.data),
        };
        Live { table, ..*self }
    }

    // The same for copies that go through these rows.
    pub fn over(&self, p: &Part, rows: &'a [Row]) -> Live<'a> {
        if rows.is_empty() {
            return *self;
        }
        let both = |(m, s): (f32, f32), r: &Row| (m.max(r.value), s + r.value);
        let (most, sum) = rows.iter().fold((0.0, 0.0), both);
        let table = if p.data.is_empty() { rows } else { self.table };
        Live {
            most,
            sum,
            table,
            ..*self
        }
    }

    // The same for one of several copies, with its row.
    pub fn copy(&self, i: usize, row: Option<&'a Row>, n: usize) -> Live<'a> {
        Live {
            i,
            n,
            j: self.i,
            chance: rnd(i + 1, 3.0 + self.i as f32 * 1.7),
            row: row.or(self.row),
            ..*self
        }
    }

    // What the names of a formula stand for, in the order of `NAMES`.
    fn usual(&self) -> [f32; NAMES.len()] {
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

    // The same with the beats behind them, and how many there are of all of them.
    fn values(&self) -> (Values, usize) {
        let (mut out, own) = ([0.0; ALONG.len() + MAX_BEATS], self.art.beats.len());
        out[..NAMES.len()].copy_from_slice(&self.usual());
        out[NAMES.len()..NAMES.len() + MAX_BEATS].copy_from_slice(&self.beats);
        (out, NAMES.len() + own.min(MAX_BEATS))
    }

    pub fn told(&self) -> Table<'a> {
        Table {
            rows: self.table,
            size: self.art.size,
        }
    }

    pub fn say(&self, formula: &str) -> f32 {
        let names = || {
            self.art
                .names(false)
                .iter()
                .map(|n| n.to_string())
                .collect()
        };
        let Some(f) = drawn(formula, self.which, names) else {
            return 0.0;
        };
        let (all, n) = self.values();
        f.reading(&all[..n], self.told())
    }

    pub fn num(&self, n: &Num) -> f32 {
        match n {
            Num::Is(v) => *v,
            Num::Says(f) => self.say(f),
            Num::Keys(k) => led(k, self.t, self.len),
        }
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
        let own = if own.is_empty() { self.bare } else { own };
        let (tone, alpha) = self.art.tone(own)?;
        Some((tone, alpha * much.parse::<f32>().unwrap_or(1.0)))
    }

    pub fn ink(&self, said: &str) -> [f32; 3] {
        self.tone(said).map_or([0.5; 3], |t| t.0)
    }
}
