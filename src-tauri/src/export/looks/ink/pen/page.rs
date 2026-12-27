use super::turn::{after, flat, undo, Turn, STILL};
use crate::export::looks::core::space::Mat;

// The sheet that words are drawn on. It is 1080 high, or 1080 wide when the video is upright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub size: [f32; 2],
    pub k: f32,
    // From window units to the page, for what points at something in the window.
    pub on_window: Mat,
}

impl Page {
    pub fn of(out: [f32; 2], on_window: Mat) -> Page {
        let k = out[0].min(out[1]) / 1080.0;
        Page {
            size: [out[0] / k, out[1] / k],
            k,
            on_window,
        }
    }
}

// Only what lies in this rounded box is drawn. `to` leads from the page into the box, with 0, 0 in its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub to: Turn,
    pub half: [f32; 2],
    pub round: f32,
}

impl Clip {
    pub fn of(at: &Turn, [x0, y0, x1, y1]: [f32; 4], round: f32) -> Clip {
        let mid = flat([1.0, 0.0, 0.0, 1.0, (x0 + x1) / 2.0, (y0 + y1) / 2.0]);
        Clip {
            to: undo(&after(at, &mid)),
            half: [(x1 - x0).max(0.0) / 2.0, (y1 - y0).max(0.0) / 2.0],
            round,
        }
    }
}

pub const OPEN: Clip = Clip {
    to: STILL,
    half: [1e6, 1e6],
    round: 0.0,
};
