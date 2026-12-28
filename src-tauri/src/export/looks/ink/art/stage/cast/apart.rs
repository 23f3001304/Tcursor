use super::super::super::live::Live;
use super::{Cast, Known};
use crate::edit::art::part::stage::{Apart, Axis};
use crate::export::looks::solid::place::{add, by, dot, long, unit, P3};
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
    // What some things stand for has moved with them.
    fn moved(&mut self, all: &Range<usize>, by: &Place) {
        let inside = |k: &&mut Known| {
            let r = &k.things;
            !r.is_empty() && r.start >= all.start && r.end <= all.end
        };
        for k in self.known.values_mut().filter(inside) {
            k.place = by.after(&k.place);
        }
    }

    // How far some things reach along three ways, as if nothing of them was cut off, with those that are gone.
    fn reach(&self, all: &Range<usize>, gone: &Range<usize>, ways: &[P3; 3]) -> Room {
        let mut out = [[f32::MAX, f32::MIN]; 3];
        let there = all.clone().map(|i| (&self.whole[i], self.things[i].place));
        let gone = self.gone[gone.clone()].iter().map(|(m, p)| (m, *p));
        for (mesh, place) in there.chain(gone) {
            for p in &mesh.points {
                let p = place.put(*p);
                for (o, way) in out.iter_mut().zip(ways) {
                    let v = dot(p, *way);
                    *o = [o[0].min(v), o[1].max(v)];
                }
            }
        }
        out
    }

    // The middle of a part, and how deep it is. A group is as deep as what is in it.
    pub fn deep(&self, k: &Known) -> (P3, f32) {
        let mid = k.place.column(3);
        if k.size[2] > 0.0 || k.things.is_empty() && k.gone.is_empty() {
            return (mid, k.size[2]);
        }
        let way = k.place.column(2);
        let ahead = unit(way);
        let [back, front] = self.reach(&k.things, &k.gone, &[ahead; 3])[0];
        let on = (back + front) / 2.0 - dot(mid, ahead);
        (
            add(mid, by(ahead, on)),
            (front - back) / long(way).max(1e-9),
        )
    }

    // Moves the parts of something away from each other. `on` is where that stands, `parts` the things of each.
    // Gives how much larger all of it gets, in the units there.
    pub fn split(&mut self, a: &Apart, l: &Live, on: &Place, parts: &[Range<usize>]) -> [f32; 3] {
        let much = l.or(&a.much, 1.0);
        let parts: Vec<&Range<usize>> = parts.iter().filter(|r| !r.is_empty()).collect();
        if much <= 0.0 || parts.len() < 2 {
            return [0.0; 3];
        }
        let axis = match a.axis {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        };
        let ways = [axis, (axis + 1) % 3, (axis + 2) % 3].map(|c| unit(on.column(c)));
        let rooms: Vec<Room> = parts
            .iter()
            .map(|r| self.reach(r, &(0..0), &ways))
            .collect();
        let k = dot(on.column(axis), ways[0]);
        let wide = |r: &Room| (r[1][1] - r[1][0]).max(r[2][1] - r[2][0]);
        let gap = match &a.gap {
            Some(g) => l.num(g) * k,
            None => rooms.iter().map(wide).fold(0.0, f32::max) * GAP,
        };
        let ups = lifted(&rooms, gap);
        let long = |much: f32| {
            let ends = rooms
                .iter()
                .zip(&ups)
                .map(|(r, up)| r[0].map(|v| v + up * much));
            let [lo, hi] = ends.fold([f32::MAX, f32::MIN], |a, b| {
                [a[0].min(b[0]), a[1].max(b[1])]
            });
            hi - lo
        };
        let mut more = [0.0; 3];
        more[axis] = (long(much) - long(0.0)) / k;
        for (r, up) in parts.iter().zip(ups) {
            let up = Place::at(by(ways[0], up * much));
            for t in &mut self.things[(*r).clone()] {
                t.place = up.after(&t.place);
            }
            self.moved(r, &up);
        }
        more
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
