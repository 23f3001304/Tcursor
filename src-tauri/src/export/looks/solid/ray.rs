use super::place::{cross, dot, sub, P3};
use super::scene::{Mesh, Thing};

// Whether a line from `a` to `b` comes near a box.
fn meets([lo, hi]: &[P3; 2], a: P3, b: P3) -> bool {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    for i in 0..3 {
        let way = b[i] - a[i];
        if way.abs() < 1e-12 {
            if a[i] < lo[i] || a[i] > hi[i] {
                return false;
            }
            continue;
        }
        let (p, q) = ((lo[i] - a[i]) / way, (hi[i] - a[i]) / way);
        (from, to) = (from.max(p.min(q)), to.min(p.max(q)));
    }
    from <= to
}

fn crosses(m: &Mesh, f: &[u32; 3], a: P3, way: P3) -> bool {
    let [p, q, r] = f.map(|i| m.points[i as usize]);
    let (u, v) = (sub(q, p), sub(r, p));
    let h = cross(way, v);
    let det = dot(u, h);
    if det.abs() < 1e-20 {
        return false;
    }
    let s = sub(a, p);
    let x = dot(s, h) / det;
    let g = cross(s, u);
    let y = dot(way, g) / det;
    let t = dot(v, g) / det;
    x >= 0.0 && y >= 0.0 && x + y <= 1.0 && t > 1e-5 && t < 1.0
}

// How often the way from `a` to `b` goes through the surface of a thing. `room` is the box around its body.
pub fn hits(t: &Thing, room: &[P3; 2], a: P3, b: P3) -> usize {
    let back = t.place.undone();
    let (a, b) = (back.put(a), back.put(b));
    if !meets(room, a, b) {
        return 0;
    }
    let way = sub(b, a);
    let faces = t.mesh.faces.iter();
    faces.filter(|f| crosses(&t.mesh, f, a, way)).count()
}
