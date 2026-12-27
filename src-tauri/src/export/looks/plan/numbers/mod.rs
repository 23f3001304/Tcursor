pub mod dusk;
pub mod own;
mod rows;

use super::told::Told;
use super::window::shared::{gathered, Shared};
use crate::export::looks::core::space::{invert, times, turn, Mat, Pose, P2};
use crate::export::looks::core::units::{Units, View};
use own::look;
pub use rows::{row, ROWS, U};

const SHUTTER_SAMPLES: f32 = 14.0;

// Where the window and the zoom are in this frame, and where they were a shutter's length ago.
#[derive(Clone, Copy, Debug)]
pub struct Geo {
    pub units: Units,
    pub view: View,
    pub pointer: P2,
    pub was: Option<(View, P2)>,
    pub secs: f32,
}

// What a pass is for: a shape in space, the pointer's painter, a picture without its window, a shape
// made of the whole picture, or a window that fills the picture because another shape will hold it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Role {
    pub inside: bool,
    pub bare: bool,
    pub pen: bool,
    pub free: bool,
    pub inner: bool,
}

fn whole(out: P2) -> (Units, View) {
    let (w, h) = (out[0] * 0.8, out[1] * 0.8);
    let rect = crate::export::types::RectF {
        x: out[0] * 0.1,
        y: out[1] * 0.1,
        w,
        h,
    };
    let view = View {
        zoom: 1.0,
        cx: out[0] / 2.0,
        cy: out[1] / 2.0,
    };
    (Units::of(rect, 0.0, (out[0] as u32, out[1] as u32)), view)
}

// The window as large as the picture allows, in its middle.
fn close(n: &Units) -> View {
    let [w, h] = n.win.map(|v| v * n.k);
    View {
        zoom: (n.out[0] / w).min(n.out[1] / h),
        cx: n.mid[0],
        cy: n.mid[1],
    }
}

pub fn numbers(geo: &Geo, told: Option<&Told>, all: &Shared, role: Role) -> U {
    let mut u = U([[0.0; 4]; ROWS]);
    let out = geo.units.out;
    let (units, view) = match role.free {
        true => whole(out),
        false if role.inner => (geo.units, close(&geo.units)),
        false => (geo.units, geo.view),
    };
    let own = told.map(|t| &t.state);
    let pose = match role.free {
        true => own.and_then(|s| s.stand).unwrap_or_default(),
        false => all.pose,
    };
    let flat_k = units.k;
    let k = flat_k * if role.inside { 1.0 } else { view.zoom };
    let map = units.plane(&pose, view);
    planes(
        &mut u,
        &units,
        view,
        &map,
        &pose,
        own.and_then(|s| s.card),
        all,
    );
    let r = &mut u.0;
    let e = all.back;
    r[row::WALL] = [
        view.cx / out[0] + all.drift[0],
        view.cy / out[1] + all.drift[1],
        1.0 / (view.zoom * (1.0 + 0.09 * e) * all.far),
        k,
    ];
    let shadow = (0.52 + 0.2 * e) * all.lifted;
    r[row::LOOK] = [units.corner, all.sheen, all.sheen_at, shadow];
    let slab = if all.slab > 0.05 { 1.0 } else { 0.0 };
    let deep = own.map_or(0.12, |s| s.deep) * out[1];
    r[row::SHADE] = [34.0 + 34.0 * e, slab, 0.0, deep];
    pointer(r, geo, role, all.hand);
    place(r, &units, view, &pose, k, flat_k, role);
    r[row::SIZE] = [out[0], out[1], geo.secs, 0.0];
    r[row::PICS] = [
        told.map_or(0.0, |t| t.stills[1] as f32),
        0.0,
        if role.bare { 1.0 } else { 0.0 },
        out[1] * 0.5 / 15f32.to_radians().tan(),
    ];
    let first = told.map_or(0.0, |t| t.stills[0] as f32);
    r[row::WIN] = [units.win[0], units.win[1], all.lifted, first];
    let scale = [
        flat_k * geo.view.zoom / out[0],
        flat_k * geo.view.zoom / out[1],
    ];
    let shift = |i: usize, c: f32| {
        ((units.mid[i] - units.win[i] / 2.0 * flat_k - c) * geo.view.zoom) / out[i] + 0.5
    };
    r[row::LAYER] = [
        scale[0],
        scale[1],
        shift(0, geo.view.cx),
        shift(1, geo.view.cy),
    ];
    r[row::FLIP] = [0.0, 0.0, all.dark, all.show];
    r[row::TINT] = [1.0; 4];
    r[row::TINT2] = [1.0; 4];
    if let Some(t) = told {
        look(r, t, &units, &map, k, role.inside);
    }
    u
}

fn rows(u: &mut U, at: usize, m: &Mat) {
    for (i, r) in m.iter().enumerate() {
        u.0[at + i] = [r[0] as f32, r[1] as f32, r[2] as f32, 0.0];
    }
}

fn planes(
    u: &mut U,
    n: &Units,
    view: View,
    map: &Mat,
    pose: &Pose,
    card: Option<Pose>,
    all: &Shared,
) {
    rows(u, row::INV, &invert(map));
    let back = card.unwrap_or(Pose {
        off: all.slab,
        ..*pose
    });
    rows(u, row::BACK, &invert(&n.plane(&back, view)));
    let e = all.back;
    let fall = Pose {
        rx: pose.rx * 0.8,
        ry: pose.ry * 0.8,
        x: pose.x + 40.0 * e,
        y: pose.y + 34.0 + 46.0 * e,
        off: 20.0 + 150.0 * e,
        ..*pose
    };
    rows(u, row::FALL, &invert(&n.plane(&fall, view)));
}

fn pointer(r: &mut [[f32; 4]; ROWS], geo: &Geo, role: Role, hand: f32) {
    let [x, y] = geo.pointer;
    let (view, was) = (geo.view, geo.was.unwrap_or((geo.view, geo.pointer)));
    r[row::CUR] = [x, y, 0.0, if role.pen { hand } else { 0.0 }];
    r[row::CUR2] = [0.0, 0.0, was.1[0], was.1[1]];
    let q = was.0;
    r[row::MOVE] = [
        (view.cx - q.cx) * q.zoom,
        (view.cy - q.cy) * q.zoom,
        q.zoom / view.zoom,
        if geo.was.is_some() {
            SHUTTER_SAMPLES
        } else {
            1.0
        },
    ];
}

// Shapes stand around the middle of the window; the zoom and the window's own place come last.
fn place(
    r: &mut [[f32; 4]; ROWS],
    n: &Units,
    view: View,
    pose: &Pose,
    k: f32,
    flat_k: f32,
    role: Role,
) {
    let t = times(&turn(pose.rx, pose.ry, pose.rz), &turn(0.0, 0.0, pose.spin));
    let move_ = [pose.x, pose.y, pose.z].map(|v| v * if role.inside { flat_k } else { k });
    for i in 0..3 {
        let [a, b, c] = t[i].map(|v| v as f32 * pose.grow);
        r[row::POSE + i] = [a, b, c, move_[i]];
    }
    r[row::CAM] = match role.inside {
        true => [view.zoom, n.mid[0] - view.cx, n.mid[1] - view.cy, 0.0],
        false => [1.0, 0.0, 0.0, 0.0],
    };
}

// The moving sea behind the window: how high the sun is, and the clock of its waves.
pub fn sea(geo: &Geo, t: &Told) -> U {
    let mut u = U([[0.0; 4]; ROWS]);
    let [sun, speed] = t.state.sea.unwrap_or_default();
    let secs = t.live.run;
    let breath = 0.06 * (secs / 16.0 * std::f32::consts::TAU).sin();
    u.0[row::SIZE] = [geo.units.out[0], geo.units.out[1], secs, 0.0];
    u.0[row::KNOB] = [
        t.live.look.strength,
        0.08 + 0.55 * sun + breath,
        4.0 + secs * 1.2 * speed,
        0.0,
    ];
    u.0[row::FLIP][3] = t.show();
    u
}

// The hits a pass sees when the window has flown away. `k` says how far it has.
pub fn pull_in(t: &mut Told, win: P2, k: f32) {
    t.hits = gathered(&t.hits, win, k);
}

#[cfg(test)]
#[path = "numbers_tests.rs"]
mod tests;
