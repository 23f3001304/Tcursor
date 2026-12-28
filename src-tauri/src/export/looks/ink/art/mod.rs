mod area;
mod cam;
pub mod carry;
mod chart;
mod draw;
mod ground;
mod live;
mod part;
mod picture;
mod places;
pub mod stage;

use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::{Art, Fit};
use crate::edit::words::place::{Behind, Hold};
use crate::export::looks::core::space::{mix, smooth, times, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::pen::turn::{after, of};
use crate::export::looks::ink::pen::Pen;
use crate::export::looks::plan::haze::{DARKEST, SOFTEST};
pub use area::area;
use carry::{gives_way, goes_home, ties, Ties};
use live::Live;
pub use part::due::GROWS;
use std::borrow::Cow;
use std::collections::HashMap;

// How much of the picture's width and height a drawing takes at the most.
const ROOM: [f32; 2] = [0.88, 0.84];
const WINDOW: f32 = 864.0;
const FADE: f32 = 0.35;
// A ground that hides everything is there before its drawing and stays until the drawing has gone, or the
// recording would shine through the drawing. Seconds: how fast it comes, how fast it goes, and how much
// earlier the drawing is gone.
const HIDES: [f32; 3] = [0.35, 0.4, 0.3];

// How large one unit of the sheet is on a page of this size.
pub fn unit(art: &Art, page: [f32; 2]) -> f32 {
    let [w, h] = [0, 1].map(|i| page[i] / art.size[i].max(1.0));
    match (art.fit, art.hold) {
        (Fit::Cover | Fit::Page, _) => w.max(h),
        (_, Hold::Window) => w.min(h),
        _ => (w * ROOM[0]).min(h * ROOM[1]),
    }
}

fn there(n: &Now) -> f32 {
    let (t, len) = (n.c.run, n.c.len);
    let side = 0.6f32.min(len * 0.4);
    let come = if n.open.0 { 1.0 } else { smooth(t, 0.0, side) };
    let go = if n.open.1 {
        0.0
    } else {
        smooth(t, len - side, len)
    };
    come * (1.0 - go)
}

// Short blocks have less time for it.
fn hides(len: f32) -> [f32; 3] {
    HIDES.map(|v| v * (len / 2.0).min(1.0))
}

// How much of the ground is there at `t` of `len` seconds. `open` is as in `Now`.
fn hidden(b: &Behind, (t, len): (f32, f32), open: (bool, bool)) -> f32 {
    let [come, go, _] = hides(len);
    let here = 1.0 - (1.0 - t / come).clamp(0.0, 1.0).powi(3);
    let still = smooth(len - t, 0.0, go);
    b.much * if open.0 { 1.0 } else { here } * if open.1 { 1.0 } else { still }
}

// How long the drawing on it is there.
fn lasts(b: &Behind, len: f32, open: (bool, bool)) -> f32 {
    let early = if b.hides() && !open.1 {
        hides(len)[2]
    } else {
        0.0
    };
    len - early
}

fn fading(len: f32) -> Move {
    Move {
        how: How::Fade,
        secs: FADE.min(len * 0.3),
        ..Move::default()
    }
}

pub fn tell(n: &Now) -> State {
    let Some(b) = n.art.map(|a| &a.behind) else {
        return State::default();
    };
    let e = there(n);
    // What the drawing before did to the recording goes over into what this one does.
    let was = gives_way(n);
    let over = |of: fn(&Behind) -> f32| {
        let own = of(b) * e;
        was.map_or(own, |(a, k)| mix(of(&a.behind), own, k))
    };
    let back = over(|b| b.back);
    State {
        blur: SOFTEST * over(|b| b.soft),
        b: DARKEST * over(|b| b.dark),
        pose: (back > 0.0).then_some(Pose {
            grow: 1.0 - 0.18 * back,
            ..FLAT
        }),
        ..State::default()
    }
}

// INVARIANT: only the ground of a set of colours is lit by itself. A colour that somebody picked stays flat
// unless they ask for light.
fn floor(pen: &mut Pen, art: &Art, much: f32, t: f32, within: Option<places::Frame>) {
    let Some(said) = art.behind.tone.as_deref() else {
        return;
    };
    let Some((tone, alpha)) = art.tone(said) else {
        return;
    };
    let usual = if said == "ground" { 1.0 } else { 0.0 };
    let lamp = art.behind.light.unwrap_or(usual);
    ground::ground(pen, tone, alpha * much, lamp, t, within);
}

// A camera that flies over the sheet needs a shutter. `blur` says how long it is open, as a part of a frame.
const OPEN: f32 = 0.5;

// The drawing in the shape of what it fills.
fn fit<'a>(art: &'a Art, pen: &Pen, n: &Now) -> Cow<'a, Art> {
    art.on(match art.hold {
        Hold::Window => n.win,
        Hold::Picture => pen.page.size,
    })
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(art) = n.art else { return };
    let art = &*fit(art, pen, n);
    let usual = if art.view.is_empty() { 0.0 } else { OPEN };
    let open = art.blur.unwrap_or(usual) * n.dt;
    if open <= 0.0 {
        return drawn(pen, art, n, 0.0);
    }
    let solid = |a: &&Art| a.all().into_iter().any(stage::solid);
    if art.whole().iter().any(solid) {
        let mut scout = pen.scout();
        scout.apart(|pen| drawn(pen, art, n, -open / 2.0));
        drawn(&mut scout, art, n, open / 2.0);
        (pen.seen, pen.drawn) = (scout.seen, HashMap::new());
    }
    pen.apart(|pen| drawn(pen, art, n, -open / 2.0));
    pen.again = Some(pen.many());
    drawn(pen, art, n, open / 2.0);
}

// The drawing as it is so many seconds beside the middle of the frame.
fn drawn(pen: &mut Pen, art: &Art, n: &Now, aside: f32) {
    let b = &art.behind;
    let t = n.c.run + aside;
    let much = if b.hides() {
        hidden(b, (n.c.run, n.c.len), n.open)
    } else {
        b.much * there(n)
    };
    if let Some((was, k)) = gives_way(n) {
        // INVARIANT: the old ground stays until the new one hides it, or the recording shines through in between.
        let left = if b.hides() { 1.0 } else { 1.0 - k };
        let before = n.before.map_or(0.0, |near| near.len);
        floor(pen, was, was.behind.much * left, before + t, None);
        floor(pen, art, much * k, t, None);
    } else {
        floor(pen, art, much, t, None);
    }
    let ties = ties(pen, art, n, aside);
    on_page(pen, art, n, aside, ties);
}

// Its sheet on the page, without the ground.
fn on_page<'a>(pen: &mut Pen, art: &'a Art, n: &Now<'a>, aside: f32, ties: Ties<'a>) {
    let (mut page, [w, h]) = (pen.page.size, art.size);
    let flies = !art.view.is_empty();
    if art.hold == Hold::Picture && art.fit == Fit::Inside && !flies {
        let [top, low] = n.lines.map(|part| part * page[1]);
        pen.shift(0.0, top);
        page[1] -= top + low;
    }
    if art.hold == Hold::Window {
        let k = WINDOW / n.win[0].min(n.win[1]).max(1.0);
        let small = 1.0 / k as f64;
        let on = [[small, 0.0, 0.0], [0.0, small, 0.0], [0.0, 0.0, 1.0]];
        pen.at = after(&pen.at, &of(&times(&pen.page.on_window, &on)));
        page = n.win.map(|v| v * k);
    }
    pen.shift(page[0] / 2.0, page[1] / 2.0);
    if !flies {
        let k = unit(art, page);
        pen.scale(k, k);
        pen.shift(-w / 2.0, -h / 2.0);
    }
    let len = lasts(&art.behind, n.c.len, n.open);
    let live = Live {
        films: n.films,
        aside,
        ..Live::of(art, (n.c.run + aside).max(0.0), len)
    };
    // A cut takes everything away at once.
    let fade = match n.stays {
        true => Move {
            how: How::None,
            ..Move::default()
        },
        false => Move {
            at: goes_home(art).unwrap_or(0.0).into(),
            ..fading(len)
        },
    };
    let go = art.go.as_ref().unwrap_or(&fade);
    let page = flies.then_some(page);
    part::sheet(pen, &live, page, (art.come.as_ref(), go), ties);
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;

#[cfg(test)]
mod counted_tests;

#[cfg(test)]
mod wild_tests;
