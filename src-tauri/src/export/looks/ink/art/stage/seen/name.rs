use crate::export::looks::solid::{Eye, Scene, Thing, Window};
use crate::shelf::Image;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub struct Sum(u64);

impl Sum {
    pub fn new(from: u64) -> Sum {
        Sum(from ^ 0x9e37_79b9_7f4a_7c15)
    }

    pub fn add(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(23) ^ v).wrapping_mul(0x2127_599b_f432_5c37);
    }

    pub fn numbers(&mut self, all: impl IntoIterator<Item = f32>) {
        for v in all {
            self.add(v.to_bits() as u64 + 1);
        }
    }

    // The number of all of it with one more.
    pub fn with(mut self, v: u64) -> u64 {
        self.add(v);
        self.end()
    }

    pub fn end(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
}

// The number of a part by its name and of which copy it is.
pub fn key(id: &str, i: usize) -> u64 {
    let mut s = Sum::new(i as u64);
    id.bytes().for_each(|b| s.add(b as u64));
    s.end()
}

fn eye(s: &mut Sum, e: &Eye) {
    s.numbers([e.near, e.turn, e.tip, e.roll, e.zoom]);
    s.numbers(e.at);
}

fn thing(s: &mut Sum, t: &Thing) {
    let m = &t.mesh;
    s.add(m.points.len() as u64);
    s.add(m.faces.len() as u64);
    s.numbers(m.points.iter().flatten().copied());
    s.numbers(t.place.0.into_iter().flatten());
    let k = &t.skin;
    s.numbers(k.tone);
    s.numbers([k.rough, k.metal, k.glow, k.alpha, k.coat]);
    s.add(k.grain as u64);
    s.add(k.holes as u64 + k.picture.as_ref().map_or(2, |p| p.size[0] as u64 + 4));
    if let Some((mesh, place)) = &t.then {
        s.numbers(mesh.points.iter().flatten().copied());
        s.numbers(place.0.into_iter().flatten());
    }
}

// A number for everything that can be seen in this picture. INVARIANT: two scenes that look different never share
// it, because pictures are kept under it. `seen` stands for the pictures from the shelf that lie on the things.
pub fn of(scene: &Scene, seen: u64, [w, h]: [usize; 2], on: &Window) -> u64 {
    let mut s = Sum::new(seen);
    let from = on.from.map(|v| v as u32 as usize);
    for [a, b] in [[w, h], from, on.of, [on.fades as usize; 2]] {
        s.add((a as u64) << 32 | b as u64);
    }
    eye(&mut s, &scene.eye);
    if let Some(e) = &scene.then {
        eye(&mut s, e);
    }
    if let Some(f) = &scene.focus {
        s.numbers(f.at);
        s.numbers([f.much, f.deep]);
    }
    let l = &scene.lamp;
    s.add(l.with_eye as u64);
    s.numbers([
        l.turn, l.up, l.strength, l.warm, l.soft, l.fill, l.rim, l.shade,
    ]);
    if let Some(g) = &scene.ground {
        s.numbers([g.high, g.alpha]);
        s.numbers(g.tone);
        if let Some(c) = &g.cove {
            s.numbers(c.tone);
            s.numbers([c.mirror]);
        }
    }
    scene.things.iter().for_each(|t| thing(&mut s, t));
    s.end()
}

#[derive(Default)]
struct Kept {
    new: HashMap<u64, Arc<Image>>,
    old: HashMap<u64, Arc<Image>>,
    bytes: usize,
}

const HALF: usize = 96 << 20;

// The picture under this number, drawn only when it is not one of the last ones: a stage that stands still costs
// nothing, and neither does going back by a frame.
pub fn kept(name: u64, draw: impl FnOnce() -> Image) -> Arc<Image> {
    static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
    let all = || KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let known = |k: &Kept| k.new.get(&name).or_else(|| k.old.get(&name)).cloned();
    if let Some(image) = all().as_ref().and_then(known) {
        return image;
    }
    let image = Arc::new(draw());
    let mut lock = all();
    let k = lock.get_or_insert_default();
    k.bytes += image.data.len();
    k.new.insert(name, image.clone());
    if k.bytes > HALF {
        (k.old, k.bytes) = (std::mem::take(&mut k.new), 0);
    }
    image
}
