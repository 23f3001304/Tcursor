use super::act::needs;
use super::{items, turnouts, Ground};
use crate::edit::words::finish::{Finish, Kind, When};
use crate::edit::words::place::{Hold, Show};
use crate::edit::words::Words;
use crate::export::looks::core::space::{smooth, Pose, FLAT};
use crate::export::looks::core::state::{Card, Now, State};
use crate::export::looks::ink::kit::rnd;
use crate::export::looks::plan::told::{DARKEST, SOFTEST};

const KINDS: usize = 12;
const LONG_AGO: f32 = 99.0;

// Bursts: now and then, for a short moment, with a flicker inside.
fn burst(t: f32) -> f32 {
    let (i, f) = ((t / 1.15).floor(), (t / 1.15).fract());
    let from = rnd(i as usize + 1, 2.0) * 0.6;
    let long = 0.12 + 0.14 * rnd(i as usize + 1, 9.0);
    let on = (from..from + long).contains(&f);
    if on {
        0.55 + 0.45 * rnd((t * 24.0) as usize + 1, 4.0)
    } else {
        0.0
    }
}

// How near this moment is to the one at which a line or a word gives way to the next.
fn turns(w: &Words, t: f32, len: f32) -> f32 {
    let all = turnouts(w, len);
    let near = |from: f32, shared: f32| {
        let (mid, wide) = (from + shared / 2.0, shared.max(0.2) * 0.75);
        1.0 - smooth((t - mid).abs(), wide * 0.35, wide)
    };
    let each = all
        .windows(2)
        .map(|w| near(w[1].from, w[0].from + w[0].len - w[1].from));
    each.fold(0.0, f32::max)
}

fn much(w: &Words, f: &Finish, t: f32, len: f32) -> f32 {
    let [come, go] = needs(w);
    let coming = 1.0 - smooth(t, 0.0, come.max(0.4).min(len * 0.6));
    let leaving = smooth(t, len - go.max(0.4).min(len * 0.6), len);
    let on = match f.when {
        When::Always => 1.0,
        When::Coming => coming,
        When::Leaving => leaving,
        When::Ends => coming.max(leaving),
        When::Bursts => burst(t),
        When::Turns => turns(w, t, len),
    };
    on * f.much
}

// How strong each finish is at this moment, in the order of `Kind`.
pub fn finishes(w: &Words, t: f32, len: f32) -> [f32; KINDS] {
    let mut out = [0.0f32; KINDS];
    for f in w.ink.finish.iter().chain(&w.finish) {
        let at = &mut out[f.look as usize];
        *at = at.max(much(w, f, t, len));
    }
    out
}

// How much of the letters' shape is changed. A shadow on their sheet would be changed as if it were a letter.
pub fn reshaped(w: &Words, t: f32, len: f32) -> f32 {
    let f = finishes(w, t, len);
    let kinds = [
        Kind::Liquid,
        Kind::Glass,
        Kind::Dots,
        Kind::Pixels,
        Kind::Lines,
        Kind::Long,
        Kind::Picture,
    ];
    let most = kinds.iter().map(|k| f[*k as usize]).fold(0.0, f32::max);
    (most * 5.0).min(1.0)
}

// Where the middle of the text is in the picture, from 0 to 1, and how high its letters are in parts of the
// picture's short side.
fn stands(n: &Now, w: &Words) -> ([f32; 2], f32) {
    let [l, t, r, b] = n.room;
    let all = [(r - l).max(1.0), (b - t).max(1.0)];
    let short = all[0].min(all[1]);
    let on_window = w.spot.hold == Hold::Window;
    let ground = Ground::flat(w, all, n.win);
    let k = ground.size[0] / if on_window { n.win[0].max(1.0) } else { all[0] };
    let size = items(w, &ground, n.c.run, n.c.len)
        .first()
        .map(|i| i.set.size);
    let em = size.unwrap_or(w.face.size * 1080.0) / k / short;
    let at = w.spot.at;
    let mid = match on_window {
        true => [
            (at[0] * n.win[0] - l) / all[0],
            (at[1] * n.win[1] - t) / all[1],
        ],
        false => at,
    };
    (mid, em)
}

fn raw(rect: [f32; 4]) -> Card {
    Card {
        rect,
        ..Card::default()
    }
}

// What the picture does behind the text, and the numbers for the pass `text`: they lie where other looks have
// the parts of the window.
pub fn tell(n: &Now) -> State {
    let Some(w) = n.free else {
        return State::default();
    };
    let (t, len) = (n.c.run, n.c.len);
    let side = 0.7f32.min(len * 0.4);
    let e = smooth(t, 0.0, side) * (1.0 - smooth(t, len - side, len));
    let b = &w.behind;
    let f = finishes(w, t, len);
    let [come, go] = needs(w).map(|v| v.max(0.4).min(len / 2.0));
    let there = smooth(t, 0.0, come) * (1.0 - smooth(t, len - go, len));
    let (mid, em) = stands(n, w);
    let glow = super::draw::tint::tones(&w.ink.tones)[0];
    let own = super::draw::tint::tone(&w.ink.glow_tone, glow);
    let mut cards: Vec<Card> = f.chunks(4).map(|c| raw([c[0], c[1], c[2], c[3]])).collect();
    cards.push(raw([own[0], own[1], own[2], em]));
    // `own_warp` and `own_air` also know the pointer and the last click: they lie beside the cards.
    let [l, top, r, b_] = n.room;
    let onto = |p: [f32; 2]| {
        let part = [
            (p[0] - l) / (r - l).max(1.0),
            (p[1] - top) / (b_ - top).max(1.0),
        ];
        part
    };
    let click = n.clicks.last();
    let at = [onto(n.pointer), onto(click.map_or([-1e4; 2], |c| c.at))];
    let beside = |rect: [f32; 4], [up, corner]: [f32; 2]| Card { rect, up, corner };
    cards.push(beside([mid[0], mid[1], w.spot.wide, 0.0], at[0]));
    let age = click.map_or(LONG_AGO, |c| c.age);
    cards.push(beside([len - t, len, there, age], at[1]));
    if let Some(flat) = &b.tone {
        let c = super::draw::tint::tone(&Some(flat.clone()), glow);
        let much = if b.hides() { 1.0 } else { b.much * e };
        cards.push(raw([c[0], c[1], c[2], much]));
    }
    State {
        blur: SOFTEST * b.soft * e,
        b: DARKEST * b.dark * e,
        p: (w.show != Show::Together) as u8 as f32,
        pose: (b.back > 0.0).then_some(Pose {
            grow: 1.0 - 0.18 * b.back * e,
            ..FLAT
        }),
        cards,
        ..State::default()
    }
}
