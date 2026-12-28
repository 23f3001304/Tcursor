use super::{letters, Drawn};
use crate::edit::made::names::EVERY;
use crate::edit::made::parts::{Of, Part};
use crate::edit::made::{Made, On};
use crate::edit::words::place::Hold;
use crate::edit::words::Words;
use crate::export::looks::core::opts::rgb;
use crate::export::looks::core::space::{mix, put, times, turn, Mat, P2};
use crate::export::looks::ink::free::act::ease::ease;
use crate::export::looks::ink::free::{measure::area, middle, Ground};
use crate::export::looks::plan::numbers::{row, Geo, U};
use crate::export::looks::plan::told::Told;

// The rows behind the tones that `EVERY` lies in, and those of the sheets. `code` reads them there.
const TONES: usize = 6;
const SHEET: usize = 14;
const _: () = assert!(TONES + EVERY.len().div_ceil(4) <= SHEET);
// The last number of a tone's row is free for one of the effect: how much of the ground there is, and 1 when a
// change-over has nothing to come from, 2 when it has nothing to go to.
const GROUND: usize = 1;
const BARE: usize = 2;
const LONG_AGO: f32 = 100.0;
const STEPS: f32 = 30.0;

// Where an effect looks from: at the finished picture through `map`, or, when the window stands in space, at
// the window alone, whose middle is then the middle of everything and which the zoom only moves at the end.
#[derive(Clone, Copy)]
pub struct Eye<'a> {
    pub geo: &'a Geo,
    pub map: &'a Mat,
    pub space: bool,
}

impl Eye<'_> {
    // Window units to picture heights from the middle.
    fn at(&self, p: P2) -> P2 {
        let n = &self.geo.units;
        if self.space {
            return [0, 1].map(|i| (p[i] - n.win[i] / 2.0) * n.k / n.out[1]);
        }
        let q = put(self.map, p);
        [0, 1].map(|i| (q[i] - n.out[i] / 2.0) / n.out[1])
    }

    fn scale(&self) -> f32 {
        let zoom = if self.space { 1.0 } else { self.geo.view.zoom };
        self.geo.units.k * zoom / self.geo.units.out[1]
    }
}

// How far the effect is in, from 0 to 1. One for the whole video always is.
fn there(m: &Made, run: f32, len: f32, whole: bool) -> f32 {
    if whole {
        return 1.0;
    }
    let k = (len / (m.come + m.go).max(1e-3)).min(1.0);
    let side = |t: f32, secs: f32| match secs * k {
        s if s < 1e-3 => 1.0,
        s => ease(m.ease, t / s),
    };
    side(run, m.come).min(side(len - run, m.go))
}

// Letters on sheets are drawn in the middle of the picture, where none of them is cut off, and the finished
// whole is put where the text is. This is the text in that middle.
pub fn in_middle(t: &Told, d: &Drawn, eye: &Eye) -> Option<Words> {
    let w = t.live.look.words.as_deref()?;
    let n = &eye.geo.units;
    let on = n.win.map(|v| v * eye.scale());
    (d.words && d.sheets.is_some()).then(|| middle(w, on, n.out))
}

// Two corners of the place the effect is about: the box of its words, or an area of the window. Then how high
// the letters are set.
fn chosen(t: &Told, rect: [f32; 4], eye: &Eye) -> ([P2; 2], f32) {
    let ([x0, y0, x1, y1], n) = (rect, &eye.geo.units);
    let Some(w) = &t.live.look.words else {
        return ([eye.at([x0, y0]), eye.at([x1, y1])], 0.0);
    };
    let ground = Ground::flat(w, n.out, n.win);
    let [x0, y0, x1, y1] = area(w, &ground, t.live.len);
    let on_window = w.spot.hold == Hold::Window;
    let at = [[x0, y0], [x1, y1]].map(|p| match on_window {
        true => eye.at([p[0] * n.win[0], p[1] * n.win[1]]),
        false => [0, 1].map(|i| (p[i] - 0.5) * n.out[i] / n.out[1]),
    });
    let of = if on_window {
        n.win[1] * eye.scale()
    } else {
        1.0
    };
    (at, w.face.size * 1080.0 / ground.size[1] * of)
}

fn every(t: &Told, m: &Made, eye: &Eye) -> [f32; EVERY.len()] {
    let now = t.now();
    let (run, len) = (t.live.run, t.live.len);
    // Drawn animation holds every picture for a while: its clock goes in steps.
    let time = match m.fps {
        fps if fps > 0.0 => (run * fps + 1e-3).floor() / fps,
        _ => run,
    };
    let k = match m.on {
        On::Cut => now.c.through(),
        _ => (run / len.max(1e-3)).clamp(0.0, 1.0),
    };
    let frame = (run * if m.fps > 0.0 { m.fps } else { STEPS } + 1e-3).floor();
    let size = eye.scale();
    let [px, py] = eye.at(now.pointer);
    let [vx, vy] = t.speed.map(|v| v * size);
    let mut last = now.clicks.iter().rev();
    let mut click = || {
        last.next().map_or([px, py, LONG_AGO], |h| {
            let [x, y] = eye.at(h.at);
            [x, y, h.age]
        })
    };
    let ([cx, cy, ca], [lx, ly, la]) = (click(), click());
    let ([a, b], em) = chosen(
        t,
        now.rect.unwrap_or([0.0, 0.0, now.win[0], now.win[1]]),
        eye,
    );
    let mid = |i: usize| mix(a[i], b[i], 0.5);
    let out = eye.geo.units.out;
    let [win_x, win_y] = eye.at([now.win[0] / 2.0, now.win[1] / 2.0]);
    [
        time,
        (len - time).max(0.0),
        len,
        there(m, time, len, t.live.look.whole),
        k,
        t.live.look.strength,
        out[0] / out[1],
        px,
        py,
        vx,
        vy,
        cx,
        cy,
        ca,
        lx,
        ly,
        la,
        now.clicks.len() as f32,
        mid(0),
        mid(1),
        b[0] - a[0],
        b[1] - a[1],
        now.win[0] * size,
        now.win[1] * size,
        eye.geo.view.zoom,
        frame,
        eye.geo.units.corner * size,
        em,
        win_x,
        win_y,
        t.live.look.words.as_ref().map_or(1.0, |w| w.ink.light),
        1.0 / out[1],
    ]
}

// How large a sheet is and how round its corners are when it does not say so.
fn usual(d: &Drawn, all: &[f32], eye: &Eye) -> [f32; 3] {
    let at = |name: &str| all[EVERY.iter().position(|n| *n == name).unwrap_or(0)];
    match d.of {
        Of::Picture | Of::Next | Of::Words => [at("w"), 1.0, 0.0],
        Of::Window | Of::Stills => {
            let corner = eye.geo.units.corner * eye.scale();
            [at("ww"), at("wh"), corner]
        }
        Of::Tones => [at("ww"), at("wh"), 0.0],
    }
}

// How the text turns the whole that its letters became.
fn leans(t: &Told) -> Mat {
    let spot = t.live.look.words.as_ref().map(|w| w.spot);
    spot.map_or(turn(0.0, 0.0, 0.0), |s| {
        times(&turn(s.lean[0], s.lean[1], 0.0), &turn(0.0, 0.0, s.turn))
    })
}

// What a sheet's own rows hold: its size, its light, and how the camera stands.
fn sheet(u: &mut U, d: &Drawn, m: &Made, part: &Part, all: &[f32], (eye, lean): (&Eye, &Mat)) {
    let Part::Sheets(s) = part else { return };
    let of = |i: usize, usual: f32| match &d.frame[i] {
        Some(f) => f.eval(all),
        None => usual,
    };
    let [wide, high, corner] = usual(d, all, eye);
    let lies = matches!(d.of, Of::Window | Of::Stills | Of::Tones);
    let whole = s.pu.trim().is_empty() && s.pv.trim().is_empty();
    let corner = if whole { corner } else { 0.0 };
    let grow = of(8, 1.0);
    let map = times(lean, &turn(of(2, 0.0), of(3, 0.0), of(4, 0.0)));
    let r = &mut u.0;
    let at = row::PTS + SHEET;
    r[at] = [
        of(0, wide).max(0.0),
        of(1, high).max(0.0),
        of(9, corner).max(0.0),
        s.many as f32,
    ];
    let shade = if lies && m.on == On::Space { 0.7 } else { 0.0 };
    // Letters keep their own colour unless they are told to take the light.
    let light = if d.of == Of::Words { 0.0 } else { 1.0 };
    r[at + 1] = [of(10, light), of(11, 0.0), of(12, shade), 0.0];
    for i in 0..3 {
        let [a, b, c] = map[i].map(|v| v as f32 * grow);
        r[at + 2 + i] = [a, b, c, of(5 + i, 0.0)];
    }
    r[row::PICS][3] = eye.geo.units.out[1] * 0.5 / (s.eye / 2.0).to_radians().tan();
}

// Everything the code of one part reads that is the same for the whole frame.
pub fn numbers(u: &mut U, t: &Told, m: &Made, nth: usize, d: &Drawn, eye: Eye) {
    let mut all = every(t, m, &eye).to_vec();
    let mut lean = turn(0.0, 0.0, 0.0);
    let at = |name: &str| EVERY.iter().position(|n| *n == name).expect("a name");
    if d.words && d.sheets.is_some() {
        let to = ["ax", "ay"].map(|n| all[at(n)]);
        for [x, y] in [
            ["ax", "ay"],
            ["px", "py"],
            ["cx", "cy"],
            ["lx", "ly"],
            ["win_x", "win_y"],
        ] {
            all[at(x)] -= to[0];
            all[at(y)] -= to[1];
        }
        for i in 0..2 {
            u.0[row::CAM][1 + i] += to[i] * eye.geo.units.out[1];
        }
        lean = leans(t);
    } else if let Some(w) = &t.live.look.words {
        let (s, c) = w.spot.turn.to_radians().sin_cos();
        let [wide, high] = ["aw", "ah"].map(|n| all[at(n)]);
        all[at("aw")] = wide * c.abs() + high * s.abs();
        all[at("ah")] = wide * s.abs() + high * c.abs();
    }
    let word = letters::laid(m, eye.geo.units.out);
    word.iter().for_each(|w| w.about(&mut all));
    u.0[row::SIZE][2] = all[0];
    for (i, c) in m
        .tones
        .iter()
        .filter_map(|t| rgb(t))
        .take(TONES)
        .enumerate()
    {
        u.0[row::PTS + i] = [c[0], c[1], c[2], 0.0];
        u.0[row::PTS][3] = (i + 1) as f32;
    }
    for (i, v) in all.iter().enumerate() {
        u.0[row::PTS + TONES + i / 4][i % 4] = *v;
    }
    all.extend(word.iter().flat_map(|w| w.tell(u)));
    let (from, to) = t.live.open;
    u.0[row::PTS + BARE][3] = from as u8 as f32 + 2.0 * to as u8 as f32;
    u.0[row::PTS + GROUND][3] = m.ground;
    // Light and shadows of the words fade with them, but the picture there does not get brighter.
    if !d.words {
        if !d.asks {
            u.0[row::CUR][2] = 0.0;
        }
        u.0[row::CUR2][1] = 0.0;
    }
    u.0[row::OPT] = [0.0; 4];
    u.0[row::OPT + 1] = [0.0; 4];
    for (i, k) in m.knobs.iter().enumerate().take(8) {
        let v = k.value(&t.live.look.set);
        u.0[row::OPT + i / 4][i % 4] = v;
        all.push(v);
    }
    u.0[row::FLIP][3] = 1.0;
    sheet(u, d, m, &m.parts[nth], &all, (&eye, &lean));
}
