use crate::edit::look::LookValue;
use crate::edit::words::FREE_TEXT;
use crate::export::looks::catalog::{catalog, entry, Entry, Kind};
use crate::export::looks::core::clock::Clock;
use crate::export::looks::core::opts::Opts;
use crate::export::looks::core::space::{times, FLAT, P2};
use crate::export::looks::core::state::{Hit, Now, Spoken};
use crate::export::looks::core::units::{Units, View};
use crate::export::looks::ink::pen::{Ink, Page, Pen};
use crate::export::looks::story::gear;
use crate::export::types::RectF;
use std::collections::BTreeMap;

pub const SHAPES: [(u32, u32); 3] = [(1920, 1080), (1080, 1080), (1080, 1920)];

// Letters that fly, run past or are made to be larger than the page.
pub const LOOSE: [&str; 5] = [
    "ribbons",
    "poster",
    "fly-together",
    "through-the-letters",
    "thick-letters",
];

pub type Set = BTreeMap<String, LookValue>;

// The looks that this folder draws. A free text has tests of its own.
pub fn ours() -> Vec<&'static Entry> {
    let own = |e: &&Entry| e.group == "words" || e.group == "business" || e.key == "pop-word";
    let made = catalog().looks.iter().filter(own);
    made.filter(|e| e.key != FREE_TEXT).collect()
}

// The same words for every setting that takes words, and one choice for one of the lists.
pub fn set(e: &Entry, words: Option<&str>, choice: Option<(&str, &str)>) -> Set {
    let own = |v: &str| LookValue::Word(v.to_string());
    let all = e.set.iter().filter(|s| s.kind == Kind::Words);
    let mut set: Set = all
        .filter_map(|s| words.map(|w| (s.key.clone(), own(w))))
        .collect();
    set.extend(choice.map(|(k, v)| (k.to_string(), own(v))));
    set
}

// Every look with each of its choices once.
pub fn choices(e: &'static Entry) -> Vec<Option<(&'static str, &'static str)>> {
    let lists = e.set.iter().filter(|s| s.kind == Kind::Pick);
    let all = lists.flat_map(|s| {
        s.choices
            .iter()
            .map(|c| Some((s.key.as_str(), c.key.as_str())))
    });
    std::iter::once(None).chain(all).collect()
}

pub struct Shot<'a> {
    pub look: &'a str,
    pub set: Set,
    pub out: (u32, u32),
    pub run: f32,
    pub len: f32,
    pub s: f32,
    // Where the clicks and the box are; none is somewhere in the middle.
    pub at: Option<P2>,
}

impl Shot<'_> {
    pub fn of<'a>(look: &'a str, set: &Set, out: (u32, u32), run: f32, len: f32) -> Shot<'a> {
        Shot {
            look,
            set: set.clone(),
            out,
            run,
            len,
            s: 0.5,
            at: None,
        }
    }

    pub fn page(&self) -> [f32; 2] {
        let k = self.out.0.min(self.out.1) as f32 / 1080.0;
        [self.out.0 as f32 / k, self.out.1 as f32 / k]
    }

    // Draws the look over a window that fills most of the picture. Clicks come a little after a second
    // and again two seconds later.
    pub fn draw(&self) -> Ink {
        let (e, g) = (entry(self.look).unwrap(), gear(self.look).unwrap());
        let (w, h) = (self.out.0 as f32, self.out.1 as f32);
        let wide = (w * 0.84).min(h * 0.8 * 16.0 / 9.0);
        let panel = RectF {
            x: (w - wide) / 2.0,
            y: (h - wide * 0.5625) / 2.0,
            w: wide,
            h: wide * 0.5625,
        };
        let units = Units::of(panel, 20.0, self.out);
        let clicks = [(1.2, [150.0, 246.0]), (3.2, [1139.0, 688.0])];
        let clicks: Vec<Hit> = clicks
            .into_iter()
            .filter(|c| c.0 <= self.run)
            .map(|(t, at)| Hit {
                at: self.at.unwrap_or(at),
                age: self.run - t,
            })
            .collect();
        let said = "These words were spoken. They follow one another".split(' ');
        let said: Vec<Spoken> = said
            .enumerate()
            .map(|(i, w)| Spoken {
                text: w.into(),
                from: 0.3 + i as f32 * 0.5,
                to: 0.7 + i as f32 * 0.5,
            })
            .collect();
        let rect = self.at.map_or([560.0, 180.0, 780.0, 300.0], |[x, y]| {
            [x - 9.0, y - 9.0, x + 9.0, y + 9.0]
        });
        let (a, b) = (units.from_px([0.0, 0.0]), units.from_px([w, h]));
        let now = Now {
            c: Clock::new(self.run, self.len, g.long, g.mid),
            open: (false, false),
            stays: false,
            films: Default::default(),
            dt: 1.0 / 60.0,
            s: self.s,
            o: Opts::new(e, &self.set),
            win: units.win,
            room: [a[0], a[1], b[0], b[1]],
            corner: 20.0,
            pointer: [600.0, 300.0],
            follow: [600.0, 300.0],
            hits: &clicks,
            clicks: &clicks,
            rect: Some(rect),
            parts: &[],
            words: &said,
            lines: [0.0; 2],
            free: None,
            art: None,
            before: None,
            next: None,
        };
        let state = (g.tell)(&now);
        let view = View {
            zoom: 1.0,
            cx: w / 2.0,
            cy: h / 2.0,
        };
        let m = units.plane(&state.pose.unwrap_or(FLAT), view);
        let k = 1080.0 / w.min(h) as f64;
        let small = [[k, 0.0, 0.0], [0.0, k, 0.0], [0.0, 0.0, 1.0]];
        let mut pen = Pen::new(Page::of([w, h], times(&small, &m)));
        if let Some(write) = g.ink {
            write(&mut pen, &now, &state);
        }
        pen.done()
    }
}
