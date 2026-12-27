use super::super::place::{add, cross, dot, long, sub, unit, P3};
use super::super::scene::Mesh;
use std::collections::HashMap;

// Faces that meet in a flatter corner than this, as a cosine, look like one round surface.
const ROUND: f32 = 0.72;

fn key(p: P3) -> [u32; 3] {
    p.map(|v| (v + 0.0).to_bits())
}

// Normals for a body that came without: smooth over round places and sharp at edges. An edge needs
// corners of its own on both sides, so there is a list of the corner that each one comes from as
// well.
pub fn with_normals(points: &[P3], uv: &[[f32; 2]], faces: &[[u32; 3]]) -> (Mesh, Vec<u32>) {
    let flat: Vec<P3> = faces
        .iter()
        .map(|f| {
            let [a, b, c] = f.map(|i| points[i as usize]);
            cross(sub(b, a), sub(c, a))
        })
        .collect();
    let mut around: HashMap<[u32; 3], Vec<u32>> = HashMap::new();
    for (i, f) in faces.iter().enumerate() {
        for c in f {
            around
                .entry(key(points[*c as usize]))
                .or_default()
                .push(i as u32);
        }
    }
    let (mut m, mut from) = (Mesh::default(), vec![]);
    let mut made: HashMap<(u32, [u32; 3]), u32> = HashMap::new();
    for (i, f) in faces.iter().enumerate() {
        let own = unit(flat[i]);
        let corners = f.map(|c| {
            let p = points[c as usize];
            // Where very many faces meet only the first ones are asked.
            let near = around[&key(p)].iter().take(64).map(|o| flat[*o as usize]);
            let all = near
                .filter(|o| dot(unit(*o), own) > ROUND)
                .fold([0.0; 3], add);
            let n = if long(all) > 0.0 { unit(all) } else { own };
            *made.entry((c, key(n))).or_insert_with(|| {
                m.points.push(p);
                from.push(c);
                m.normals.push(n);
                if let Some(t) = uv.get(c as usize) {
                    m.uv.push(*t);
                }
                m.points.len() as u32 - 1
            })
        });
        m.faces.push(corners);
    }
    (m, from)
}

// Whether every edge has a face on both sides, so that the inside can never be seen.
pub fn is_closed(points: &[P3], faces: &[[u32; 3]]) -> bool {
    let mut ids: HashMap<[u32; 3], u32> = HashMap::new();
    let at: Vec<u32> = points
        .iter()
        .map(|p| {
            let n = ids.len() as u32;
            *ids.entry(key(*p)).or_insert(n)
        })
        .collect();
    let mut open: HashMap<[u32; 2], i32> = HashMap::new();
    for f in faces {
        let [a, b, c] = f.map(|i| at[i as usize]);
        if a == b || b == c || c == a {
            continue;
        }
        for (p, q) in [(a, b), (b, c), (c, a)] {
            *open.entry([p.min(q), p.max(q)]).or_default() += if p < q { 1 } else { -1 };
        }
    }
    // Faces that all look inwards would vanish, so the room that they take has to be counted from
    // outside.
    let room: f64 = faces
        .iter()
        .map(|f| {
            let [a, b, c] = f.map(|i| points[i as usize]);
            dot(a, cross(b, c)) as f64
        })
        .sum();
    !open.is_empty() && open.values().all(|v| *v == 0) && room > 0.0
}
