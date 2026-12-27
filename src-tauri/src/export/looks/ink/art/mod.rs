mod area;
mod chart;
mod draw;
mod live;
mod part;
mod picture;
mod places;
pub mod stage;

use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::{Art, Fit};
use crate::edit::words::place::Hold;
use crate::export::looks::core::space::{smooth, times, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::turn::{after, of, STILL};
use crate::export::looks::ink::pen::Pen;
use crate::export::looks::plan::told::{DARKEST, SOFTEST};
pub use area::area;
use live::Live;

// How much of the picture's width and height a drawing takes at the most.
const ROOM: [f32; 2] = [0.88, 0.84];
const WINDOW: f32 = 864.0;
const FADE: f32 = 0.35;

// How large one unit of the sheet is on a page of this size.
pub fn unit(art: &Art, page: [f32; 2]) -> f32 {
    let [w, h] = [0, 1].map(|i| page[i] / art.size[i].max(1.0));
    match (art.fit, art.hold) {
        (Fit::Cover, _) => w.max(h),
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

pub fn tell(n: &Now) -> State {
    let Some(b) = n.art.map(|a| &a.behind) else {
        return State::default();
    };
    let e = there(n);
    State {
        blur: SOFTEST * b.soft * e,
        b: DARKEST * b.dark * e,
        pose: (b.back > 0.0).then_some(Pose {
            grow: 1.0 - 0.18 * b.back * e,
            ..FLAT
        }),
        ..State::default()
    }
}

// A flat ground over the whole picture. It does not move with the drawing.
fn ground(pen: &mut Pen, art: &Art, much: f32) {
    let said = art.behind.tone.as_deref().and_then(|t| art.tone(t));
    let Some((tone, alpha)) = said else { return };
    let [w, h] = pen.page.size;
    pen.apart(|p| {
        p.at = STILL;
        p.fill(
            [-2.0, -2.0, w + 2.0, h + 2.0],
            0.0,
            Paint::from(tone).thin(alpha * much),
        );
    });
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(art) = n.art else { return };
    ground(pen, art, art.behind.much * there(n));
    let (mut page, [w, h]) = (pen.page.size, art.size);
    if art.hold == Hold::Picture && art.fit == Fit::Inside {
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
    let k = unit(art, page);
    pen.shift(page[0] / 2.0, page[1] / 2.0);
    pen.scale(k, k);
    pen.shift(-w / 2.0, -h / 2.0);
    let live = Live::of(art, n.c.run, n.c.len);
    let fade = Move {
        how: How::Fade,
        secs: FADE.min(n.c.len * 0.3),
        ..Move::default()
    };
    let go = art.go.as_ref().unwrap_or(&fade);
    part::sheet(pen, &live, art.come.as_ref(), go);
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
