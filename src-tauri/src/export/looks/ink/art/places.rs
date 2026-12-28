use super::draw::way::{band, way};
use super::live::Live;
use crate::edit::art::part::film::film;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::edit::art::shape::read::read;
use crate::edit::art::shape::Outline;
use crate::shelf::asset;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type Frame = [f32; 4];

type Read = HashMap<String, Option<Arc<Outline>>>;
const KEPT: usize = 2000;

// A path, read once and then remembered.
pub fn path(d: &str) -> Option<Arc<Outline>> {
    static READ: Mutex<Option<Read>> = Mutex::new(None);
    let mut lock = READ.lock().unwrap_or_else(|e| e.into_inner());
    let all = lock.get_or_insert_default();
    if let Some(o) = all.get(d) {
        return o.clone();
    }
    if all.len() > KEPT {
        all.clear();
    }
    let o = read(d).ok().map(Arc::new);
    all.insert(d.to_string(), o.clone());
    o
}

pub fn size(p: &Part, l: &Live) -> f32 {
    l.or(&p.size, 48.0).max(0.1)
}

// The box a part stands in where it rests: left, top, width and height, in the units around it.
pub fn frame(p: &Part, l: &Live) -> Frame {
    let (x, y) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
    let or = |w: f32, h: f32| [x, y, l.or(&p.w, w), l.or(&p.h, h)];
    match p.kind {
        Kind::Box | Kind::Oval => or(100.0, 100.0),
        Kind::Chart => or(800.0, 480.0),
        Kind::Stage | Kind::Paper => or(l.art.size[0], l.art.size[1]),
        Kind::Picture | Kind::Solid | Kind::Graphic => {
            // With one side given, the other follows from its proportions.
            let own = match (&p.art, film(l.asset(p))) {
                (Some(art), _) => art.size.map(|v| v.max(1.0)),
                (None, Some(f)) => {
                    let ([w, h], cut) = (l.films.size(f), l.films.cut(f, &p.shown.only));
                    let part = cut.filter(|_| p.shown.see.is_none());
                    part.map_or([w, h], |c| [w * c.around[2], h * c.around[3]])
                }
                (None, None) => asset(l.asset(p)).map_or([1.0; 2], |a| a.size.map(|v| v.max(1.0))),
            };
            let k = match p.art {
                Some(_) => 1.0,
                None => 400.0 / own[0].max(own[1]),
            };
            match (&p.w, &p.h) {
                (Some(w), None) => {
                    let w = l.num(w);
                    [x, y, w, w * own[1] / own[0]]
                }
                (None, Some(h)) => {
                    let h = l.num(h);
                    [x, y, h * own[0] / own[1], h]
                }
                _ => or(own[0] * k, own[1] * k),
            }
        }
        Kind::Icon => {
            let w = l.or(&p.w, 64.0);
            [x, y, w, l.or(&p.h, w)]
        }
        Kind::Words if p.letters.ring.is_some() => {
            let far = l.or(&p.letters.ring, 0.0).abs() + size(p, l) * 0.6;
            [x - far, y - far, 2.0 * far, 2.0 * far]
        }
        Kind::Words => {
            let lines = p.text.lines().count().max(1) as f32;
            let size = size(p, l);
            let long = p.text.lines().map(|t| t.chars().count()).max().unwrap_or(0);
            match (&p.w, p.side.unwrap_or_default()) {
                // Without a height its lines stand around `y`.
                (Some(w), _) if p.h.is_none() => {
                    let h = size * 1.15 * lines;
                    [x, y - h * p.letters.level.above(), l.num(w), h]
                }
                (Some(_), _) => or(0.0, 0.0),
                (None, side) => {
                    use crate::edit::words::ink::Side::*;
                    let wide = p
                        .letters
                        .stretch
                        .as_ref()
                        .map_or(1.0, |n| l.along(n, 0.5) / 100.0);
                    let w = long as f32 * size * 0.52 * wide;
                    let left = match side {
                        Left => x,
                        Middle => x - w / 2.0,
                        Right => x - w,
                    };
                    let h = size * 1.15 * lines;
                    let above = h * p.letters.level.above();
                    let top = if p.h.is_some() { y } else { y - above };
                    [left, top, w, l.or(&p.h, h)]
                }
            }
        }
        Kind::Path => {
            let b = path(&p.d).and_then(|o| o.bounds()).unwrap_or_default();
            [
                x + b[0],
                y + b[1],
                l.or(&p.w, b[2] - b[0]),
                l.or(&p.h, b[3] - b[1]),
            ]
        }
        Kind::Line => {
            let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            let edges = match p.band() {
                true => band(p, l, true).concat(),
                false => way(p, l),
            };
            for [px, py] in edges {
                b = [b[0].min(px), b[1].min(py), b[2].max(px), b[3].max(py)];
            }
            [x + b[0], y + b[1], b[2] - b[0], b[3] - b[1]]
        }
        Kind::Link => [x, y, 0.0, 0.0],
        Kind::Group => {
            if p.w.is_some() && p.h.is_some() {
                return or(0.0, 0.0);
            }
            let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for q in p.parts.iter().filter(|q| q.kind != Kind::Link) {
                let [px, py, w, h] = frame(q, l);
                b = [
                    b[0].min(px),
                    b[1].min(py),
                    b[2].max(px + w),
                    b[3].max(py + h),
                ];
            }
            if b[2] < b[0] {
                return or(0.0, 0.0);
            }
            [x + b[0], y + b[1], b[2] - b[0], b[3] - b[1]]
        }
    }
}

// Where every part with a name lies on the sheet, and the corner its own place counts from.
#[derive(Default)]
pub struct Places<'a> {
    all: HashMap<&'a str, (&'a Part, Frame, [f32; 2])>,
}

impl<'a> Places<'a> {
    pub fn of(l: &Live<'a>) -> Places<'a> {
        let mut out = Places::default();
        // Only links, what rides on a line and the camera ask for it.
        let asks = |p: &&Part| p.kind == Kind::Link || !p.along.is_empty();
        if !l.art.view.is_empty() || l.art.all().iter().any(asks) {
            out.walk(&l.art.parts, l, [0.0; 2]);
        }
        out
    }

    fn walk(&mut self, parts: &'a [Part], l: &Live, from: [f32; 2]) {
        for p in parts {
            let l = &l.reads(p);
            let [x, y, w, h] = frame(p, l);
            self.all
                .insert(&p.id, (p, [x + from[0], y + from[1], w, h], from));
            let own = [from[0] + l.or(&p.x, 0.0), from[1] + l.or(&p.y, 0.0)];
            self.walk(&p.parts, l, own);
        }
    }

    pub fn get(&self, id: &str) -> Option<&(&'a Part, Frame, [f32; 2])> {
        self.all.get(id)
    }
}
