use super::super::super::place::{by, cross, dot, unit, P3};
use super::super::super::scene::Lamp;
use super::from;

// A sheet of light somewhere around the scene, to be mirrored in what is glossy.
pub struct Panel {
    pub axes: [P3; 3],
    half: [f32; 2],
    pub colour: P3,
}

pub fn panel(way: P3, up: P3, half: [f32; 2], colour: P3) -> Panel {
    let side = unit(cross(up, way));
    Panel {
        axes: [side, cross(way, side), way],
        half,
        colour,
    }
}

impl Panel {
    // The share of what is mirrored in way `r` that shows the sheet. A rough surface sees it wide
    // and faint.
    pub fn mirrored(&self, r: P3, wide: f32) -> f32 {
        let [x, y, z] = self.axes.map(|a| dot(a, r));
        if z <= 0.02 {
            return 0.0;
        }
        let edge = |v: f32| v / (1.0 + v * v).sqrt();
        let one = |v: f32, h: f32| (edge((v + h) / wide) - edge((v - h) / wide)) * 0.5;
        let fade = (z * 4.0).min(1.0);
        one(x / z, self.half[0]) * one(y / z, self.half[1]) * fade
    }
}

// The sheets of light around a scene in the colours of its room. `put` turns a way as the eye sees it. A studio has a
// large card beside the eye as well, so that also a flat front shows light that goes over into dark, and a strip along
// the top from behind.
pub fn panels(l: &Lamp, sky: [P3; 3], up: P3, studio: bool, put: &impl Fn(P3) -> P3) -> Vec<Panel> {
    let (rim, fill, cool) = (l.rim, l.fill, sky[0]);
    let flat = put([0.0, 0.0, 1.0]);
    let sheet = |way: P3, half: [f32; 2], colour: P3| panel(put(way), up, half, colour);
    let mut panels = vec![
        sheet(from(l.turn + 122.0, 12.0), [0.30, 1.5], by(cool, 3.4 * rim)),
        sheet(from(l.turn - 112.0, 8.0), [0.20, 1.5], by(cool, 2.4 * rim)),
        panel(up, flat, [1.1, 0.55], by(cool, 1.5 * fill)),
        sheet(
            from(l.turn + 74.0, 6.0),
            [0.55, 0.9],
            by(sky[1], 0.9 * fill),
        ),
    ];
    if studio {
        panels.push(panel(
            put([-0.55, 0.42, 1.0]),
            up,
            [0.42, 0.34],
            [0.95, 0.97, 1.0],
        ));
        panels.push(panel(
            put([0.1, 0.55, -1.0]),
            up,
            [1.5, 0.10],
            by(cool, 1.8 * rim),
        ));
    }
    panels
}
