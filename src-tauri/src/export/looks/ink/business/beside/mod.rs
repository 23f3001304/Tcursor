pub mod points;

use crate::export::looks::core::space::{mix, Pose, FLAT, P2};
use crate::export::looks::core::state::{Now, State};

const GAP: f32 = 64.0;

// The window makes room for something: beside it on a wide page, below it on all others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub page: P2,
    pub grow: f32,
    pub window: P2,
    // The free space that is left: left, top, right, bottom.
    pub free: [f32; 4],
    pub beside: bool,
}

pub fn page(n: &Now) -> P2 {
    let (w, h) = (n.room[2] - n.room[0], n.room[3] - n.room[1]);
    let k = 1080.0 / w.min(h);
    [w * k, h * k]
}

pub fn beside(page: P2) -> bool {
    page[0] > page[1] * 1.45
}

// `high` is how much height is wanted below the window.
pub fn place(n: &Now, right: bool, high: f32) -> Place {
    let page = page(n);
    let [w, h] = page;
    let k = h / (n.room[3] - n.room[1]);
    let win = n.win.map(|v| v * k);
    if beside(page) {
        let grow = (0.57 * w / win[0]).min(0.8 * h / win[1]).min(1.0);
        let d = if right { 1.0 } else { -1.0 };
        let x0 = if right { 0.661 * w } else { 0.052 * w };
        return Place {
            page,
            grow,
            window: [w / 2.0 - d * 0.154 * w, h / 2.0],
            free: [x0, h * 0.08, x0 + 0.287 * w, h * 0.92],
            beside: true,
        };
    }
    let edge = h * 0.07;
    let most = (h - 2.0 * edge - GAP - high).max(h * 0.2);
    let grow = (0.9 * w / win[0]).min(most / win[1]).min(1.0);
    let own = grow * win[1];
    let top = ((h - own - GAP - high) / 2.0).max(edge);
    Place {
        page,
        grow,
        window: [w / 2.0, top + own / 2.0],
        free: [76.0, top + own + GAP, w - 76.0, h - edge],
        beside: false,
    }
}

// The window as a slab that goes to its place, `e` from 0 to 1. It turns a little towards the words.
pub fn stand(n: &Now, p: &Place, right: bool, e: f32) -> State {
    let k = p.page[1] / (n.room[3] - n.room[1]);
    let to = [
        p.window[0] / k + n.room[0] - n.win[0] / 2.0,
        p.window[1] / k + n.room[1] - n.win[1] / 2.0,
    ];
    let turn = match (p.beside, right) {
        (false, _) => 0.0,
        (_, true) => 13.0,
        _ => -13.0,
    };
    State {
        dark: 0.95 * e,
        slab: 13.0 * e,
        sheen: 0.4 * e,
        sheen_at: -0.3,
        back: 0.5 * e,
        pose: Some(Pose {
            x: to[0] * e,
            y: to[1] * e,
            grow: mix(1.0, p.grow, e),
            ry: turn * e,
            rx: 3.0 * e,
            ..FLAT
        }),
        ..State::default()
    }
}
