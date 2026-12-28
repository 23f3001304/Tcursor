use super::super::super::live::Live;
use super::Cast;
use crate::edit::art::part::stage::{Apart, Axis};
use crate::export::looks::solid::place::{by, dot, unit, P3};
use crate::export::looks::solid::Place;
use std::ops::Range;

// How far apart the parts lie when nothing is said, in parts of the widest one.
const GAP: f32 = 0.18;

// From where to where something reaches along three ways.
type Room = [[f32; 2]; 3];

// What only touches does not count.
const TOUCH: f32 = 1e-3;

fn meet(a: [f32; 2], b: [f32; 2]) -> bool {
    a[0] + TOUCH < b[1] && b[0] + TOUCH < a[1]
}

// How far each one goes up so that all of them lie over each other with a `gap` between them. Those side by side
// stay side by side, and the middle of all of them stays where it is.
fn lifted(rooms: &[Room], gap: f32) -> Vec<f32> {
    let mut order: Vec<usize> = (0..rooms.len()).collect();
    let mid = |i: &usize| rooms[*i][0][0] + rooms[*i][0][1];
    order.sort_by(|a, b| mid(a).total_cmp(&mid(b)));
    let mut out = vec![0.0f32; rooms.len()];
    for (n, i) in order.iter().enumerate() {
        let own = rooms[*i];
        let mut up = 0.0f32;
        for k in &order[..n] {
            let o = rooms[*k];
            if meet(own[1], o[1]) && meet(own[2], o[2]) {
                up = up.max(o[0][1] + out[*k] + gap - own[0][0]);
            } else if o[0][1] <= own[0][0] + TOUCH {
                up = up.max(out[*k]);
            }
        }
        out[*i] = up;
    }
    let low = |up: &[f32]| (0..rooms.len()).fold(f32::MAX, |v, i| v.min(rooms[i][0][0] + up[i]));
    let high = |up: &[f32]| (0..rooms.len()).fold(f32::MIN, |v, i| v.max(rooms[i][0][1] + up[i]));
    let still = vec![0.0; rooms.len()];
    let back = (low(&out) + high(&out) - low(&still) - high(&still)) / 2.0;
    out.iter().map(|v| v - back).collect()
}

impl Cast {
    // How far some things reach along three ways, as if nothing of them was cut off.
    fn reach(&self, all: &Range<usize>, ways: &[P3; 3]) -> Room {
        let mut out = [[f32::MAX, f32::MIN]; 3];
        for i in all.clone() {
            let place = self.things[i].place;
            for p in &self.whole[i].points {
                let p = place.put(*p);
                for (o, way) in out.iter_mut().zip(ways) {
                    let v = dot(p, *way);
                    *o = [o[0].min(v), o[1].max(v)];
                }
            }
        }
        out
    }

    // Moves the parts of something away from each other. `on` is where that stands, `parts` the things of each.
    pub fn split(&mut self, a: &Apart, l: &Live, on: &Place, parts: &[Range<usize>]) {
        let much = l.or(&a.much, 1.0);
        let parts: Vec<&Range<usize>> = parts.iter().filter(|r| !r.is_empty()).collect();
        if much <= 0.0 || parts.len() < 2 {
            return;
        }
        let axis = match a.axis {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        };
        let ways = [axis, (axis + 1) % 3, (axis + 2) % 3].map(|c| unit(on.column(c)));
        let rooms: Vec<Room> = parts.iter().map(|r| self.reach(r, &ways)).collect();
        let k = dot(on.column(axis), ways[0]);
        let wide = |r: &Room| (r[1][1] - r[1][0]).max(r[2][1] - r[2][0]);
        let gap = match &a.gap {
            Some(g) => l.num(g) * k,
            None => rooms.iter().map(wide).fold(0.0, f32::max) * GAP,
        };
        for (r, up) in parts.iter().zip(lifted(&rooms, gap)) {
            let up = Place::at(by(ways[0], up * much));
            for t in &mut self.things[(*r).clone()] {
                t.place = up.after(&t.place);
            }
            self.moved(r, &up);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_make_room_and_what_lies_side_by_side_stays_so() {
        let one = |low: f32, high: f32, x: f32, w: f32| [[low, high], [x, x + w], [0.0, 1.0]];
        let rooms = [
            one(0.0, 0.1, 0.0, 1.0),
            one(0.1, 0.2, 0.0, 0.3),
            one(0.1, 0.2, 0.6, 0.3),
            one(0.2, 0.3, 0.0, 1.0),
        ];
        let up = lifted(&rooms, 0.5);
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-5, "{up:?}");
        near(up[1], up[2]);
        near(up[1] - up[0], 0.5);
        near(up[3] - up[1], 0.5);
        near(up[0], -up[3]);
    }

    #[test]
    fn what_lies_inside_comes_out() {
        let up = lifted(&[[[0.0, 1.0]; 3], [[0.4, 0.6]; 3]], 0.2);
        assert!((up[1] + 0.4) - (up[0] + 1.0) > 0.199, "{up:?}");
    }
}
