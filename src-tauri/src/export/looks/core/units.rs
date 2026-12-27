use super::space::{times, turn, Mat, Pose, P2};
use crate::export::types::{Camera, RectF};

const AREA: f32 = 1334.0 * 750.0;

// The recorded window in the picture: its size in units, px per unit, and where its middle is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Units {
    pub out: P2,
    pub win: P2,
    pub k: f32,
    pub mid: P2,
    pub corner: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub zoom: f32,
    pub cx: f32,
    pub cy: f32,
}

impl View {
    pub fn of(cam: Camera) -> View {
        View {
            zoom: cam.scale.max(0.01),
            cx: cam.cx,
            cy: cam.cy,
        }
    }
}

impl Units {
    pub fn of(panel: RectF, corner_px: f32, out: (u32, u32)) -> Units {
        let (w, h) = (panel.w.max(1.0), panel.h.max(1.0));
        let k = (w * h / AREA).sqrt();
        Units {
            out: [out.0 as f32, out.1 as f32],
            win: [w / k, h / k],
            k,
            mid: [panel.x + w / 2.0, panel.y + h / 2.0],
            corner: corner_px / k,
        }
    }

    pub fn from_px(&self, p: P2) -> P2 {
        [
            (p[0] - self.mid[0]) / self.k + self.win[0] / 2.0,
            (p[1] - self.mid[1]) / self.k + self.win[1] / 2.0,
        ]
    }

    // Window units to picture pixels, seen through `view`. `off` moves the plane away along its normal.
    pub fn plane(&self, p: &Pose, view: View) -> Mat {
        let [w, h] = self.out.map(|v| v as f64);
        let [ww, wh] = self.win.map(|v| v as f64);
        let k = self.k as f64;
        let r = turn(p.rx, p.ry, p.rz);
        let d = h * 0.5 / (p.fov as f64).to_radians().mul_add(0.5, 0.0).tan();
        let at = p.at.unwrap_or([self.win[0] / 2.0, self.win[1] / 2.0]);
        let to = p.to.unwrap_or(at);
        let ([ax, ay], [tx, ty]) = (at.map(|v| v as f64), to.map(|v| v as f64));
        let (grow, off) = (p.grow as f64, p.off as f64);
        let s = k * grow;
        let col = |i: usize| (r[i][2] * off - r[i][0] * ax * grow - r[i][1] * ay * grow) * k;
        let shift = [
            self.mid[0] as f64 - w / 2.0 + (tx - ww / 2.0 + p.x as f64) * k,
            self.mid[1] as f64 - h / 2.0 + (ty - wh / 2.0 + p.y as f64) * k,
        ];
        let x = [r[0][0] * s, r[0][1] * s, col(0) + shift[0]];
        let y = [r[1][0] * s, r[1][1] * s, col(1) + shift[1]];
        let t = [
            r[2][0] * s / d,
            r[2][1] * s / d,
            1.0 + (col(2) + p.z as f64 * k) / d,
        ];
        let m = [
            std::array::from_fn(|i| x[i] + w / 2.0 * t[i]),
            std::array::from_fn(|i| y[i] + h / 2.0 * t[i]),
            t,
        ];
        let (z, cx, cy) = (view.zoom as f64, view.cx as f64, view.cy as f64);
        times(
            &[
                [z, 0.0, w / 2.0 - cx * z],
                [0.0, z, h / 2.0 - cy * z],
                [0.0, 0.0, 1.0],
            ],
            &m,
        )
    }
}

#[cfg(test)]
#[path = "units_tests.rs"]
mod tests;
