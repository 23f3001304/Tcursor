use super::super::super::scene::Thing;
use super::{Corner, Face, View, Way, NEAREST};

// What moves by less than this many pixels is drawn as if it stood still.
const STILL: f32 = 0.3;
// Nothing goes further than so many short sides of the picture while it is shown.
const MOST: f32 = 2.0;

// The way of each corner of a thing from where it is `now` to where `then` sees it. Nothing when it stands still.
pub fn ways(t: &Thing, v: &View, then: &View, now: &[Corner]) -> Vec<Way> {
    let (mesh, on) = match &t.then {
        Some((mesh, place)) if mesh.points.len() == now.len() => (mesh, place),
        _ => (&t.mesh, &t.place),
    };
    let place = then.place.after(on);
    let way = |(c, p): (&Corner, &[f32; 3])| {
        let p = place.put(*p);
        let s = then.seen(p);
        let way = [s.x - c.spot.x, s.y - c.spot.y, s.deep - c.spot.deep];
        let before = 1.0 - p[2] * then.near > NEAREST;
        match before && way.iter().all(|w| w.abs() < v.unit * MOST) {
            true => way,
            false => [0.0; 3],
        }
    };
    let all: Vec<Way> = now.iter().zip(&mesh.points).map(way).collect();
    match all.iter().any(|w| w[0].hypot(w[1]) * 2.0 > STILL) {
        true => all,
        false => vec![],
    }
}

// Makes the room and the depths of a face as large as its whole way.
pub fn along(f: &mut Face, ways: &[Way]) {
    for i in f.corners {
        let Some(w) = ways.get(i as usize) else {
            continue;
        };
        for c in 0..2 {
            f.room[c] -= w[c].abs();
            f.room[c + 2] += w[c].abs();
        }
        f.depths = [f.depths[0] - w[2].abs(), f.depths[1] + w[2].abs()];
    }
}
