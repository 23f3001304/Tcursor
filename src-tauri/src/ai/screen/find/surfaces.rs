use crate::ai::director::eyes::Frame;
use crate::ai::screen::Area;

// The picture is searched at about this width. A line of one pixel still shows there.
const WIDE: u32 = 960;
// Two neighbours closer than this are one surface, so a soft gradient is one too.
const ALIKE: u8 = 2;
// The smallest button, in pixels of the small picture.
const LEAST: (u32, u32) = (16, 10);
// How much of each side has to be there. Round corners take the rest.
const SIDE: f32 = 0.55;
const FILL: f32 = 0.8;
const SAME: f32 = 0.72;
// A small hole this much like a surface is that surface with its shadow.
const SHADOW: f32 = 0.55;
const SMALL: f32 = 0.05;
const WHOLE: f32 = 0.96;

struct Small {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

fn small(f: &Frame) -> Small {
    let k = (f.w.max(f.h) / WIDE).max(1) as usize;
    let (w, h) = ((f.w as usize / k).max(1), (f.h as usize / k).max(1));
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 3];
            for (dx, dy) in (0..k).flat_map(|dy| (0..k).map(move |dx| (dx, dy))) {
                let i = ((y * k + dy) * f.w as usize + x * k + dx) * 4;
                for (c, s) in sum.iter_mut().enumerate() {
                    *s += f.px[i + c] as u32;
                }
            }
            px.push(sum.map(|s| (s / (k * k) as u32) as u8));
        }
    }
    Small { w, h, px }
}

// One connected part, with the pixels it touches at each of its four sides.
#[derive(Clone, Default)]
struct Part {
    x: (usize, usize),
    y: (usize, usize),
    count: usize,
    sides: [usize; 4],
}

impl Part {
    fn size(&self) -> (usize, usize) {
        (self.x.1 - self.x.0 + 1, self.y.1 - self.y.0 + 1)
    }
    fn large(&self) -> bool {
        let (w, h) = self.size();
        w >= LEAST.0 as usize && h >= LEAST.1 as usize
    }
    fn has_sides(&self) -> bool {
        let (w, h) = self.size();
        let [l, r, t, b] = self.sides.map(|n| n as f32);
        l.min(r) >= SIDE * h as f32 && t.min(b) >= SIDE * w as f32
    }
    fn area(&self, s: &Small) -> Area {
        let (w, h) = (s.w as f32, s.h as f32);
        Area::to(
            self.x.0 as f32 / w,
            self.y.0 as f32 / h,
            (self.x.1 + 1) as f32 / w,
            (self.y.1 + 1) as f32 / h,
        )
    }
}

fn root(of: &mut [u32], mut i: u32) -> u32 {
    while of[i as usize] != i {
        of[i as usize] = of[of[i as usize] as usize];
        i = of[i as usize];
    }
    i
}

// The number of the part each pixel belongs to. `joined` says whether two neighbours are one.
fn label(w: usize, h: usize, joined: impl Fn(usize, usize) -> bool) -> Vec<u32> {
    let mut of: Vec<u32> = (0..(w * h) as u32).collect();
    for i in 0..w * h {
        let up = (i >= w).then(|| i - w);
        let left = (i % w > 0).then(|| i - 1);
        for n in [up, left].into_iter().flatten() {
            if joined(i, n) {
                let (a, b) = (root(&mut of, i as u32), root(&mut of, n as u32));
                of[a.max(b) as usize] = a.min(b);
            }
        }
    }
    (0..(w * h) as u32).map(|i| root(&mut of, i)).collect()
}

fn parts(of: &[u32], w: usize, h: usize) -> Vec<(u32, Part)> {
    let mut all: Vec<Option<Part>> = vec![None; w * h];
    for (i, &p) in of.iter().enumerate() {
        let (x, y) = (i % w, i / w);
        let part = all[p as usize].get_or_insert_with(|| Part {
            x: (x, x),
            y: (y, y),
            ..Part::default()
        });
        part.x = (part.x.0.min(x), part.x.1.max(x));
        part.y.1 = y;
        part.count += 1;
    }
    let near = |p: &Part| {
        let (w, h) = p.size();
        (w.min(h) / 8).clamp(1, 8)
    };
    let mut last = vec![[usize::MAX; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let id = of[y * w + x] as usize;
            let Some(p) = all[id].as_mut().filter(|p| p.large()) else {
                continue;
            };
            let n = near(p);
            for (side, on) in [(0, x < p.x.0 + n), (1, x + n > p.x.1)] {
                if on && last[id][side] != y {
                    (last[id][side], p.sides[side]) = (y, p.sides[side] + 1);
                }
            }
        }
    }
    for x in 0..w {
        for y in 0..h {
            let id = of[y * w + x] as usize;
            let Some(p) = all[id].as_mut().filter(|p| p.large()) else {
                continue;
            };
            let n = near(p);
            for (side, on) in [(2, y < p.y.0 + n), (3, y + n > p.y.1)] {
                if on && last[id][side] != x {
                    (last[id][side], p.sides[side]) = (x, p.sides[side] + 1);
                }
            }
        }
    }
    let some = all.into_iter().enumerate();
    some.filter_map(|(i, p)| p.filter(Part::large).map(|p| (i as u32, p)))
        .collect()
}

fn push(out: &mut Vec<Area>, others: &[Area], a: Area) {
    let known = |o: &Area| o.same(&a) > SAME;
    let shadow = |o: &Area| a.size() < SMALL && o.same(&a) > SHADOW;
    if (a.w < WHOLE || a.h < WHOLE) && !out.iter().any(known) && !others.iter().any(shadow) {
        out.push(a);
    }
}

// The rectangles of a page: surfaces of one colour, and what is cut out of them, such as a chart.
pub fn surfaces(f: &Frame) -> (Vec<Area>, Vec<Area>) {
    let s = small(f);
    let alike = |a: usize, b: usize| {
        let (p, q) = (s.px[a], s.px[b]);
        (0..3).all(|c| p[c].abs_diff(q[c]) <= ALIKE)
    };
    let of = label(s.w, s.h, alike);
    let found = parts(&of, s.w, s.h);
    let (mut panels, mut pictures) = (Vec::new(), Vec::new());
    for (_, p) in found.iter().filter(|(_, p)| p.has_sides()) {
        push(&mut panels, &[], p.area(&s));
    }
    let all = s.w * s.h;
    for (id, p) in found.iter().filter(|(_, p)| p.count * 30 > all) {
        let (w, h) = p.size();
        let at = |i: usize| (p.y.0 + i / w) * s.w + p.x.0 + i % w;
        let other = |i: usize| of[at(i)] != *id;
        let holes = label(w, h, |a, b| other(a) == other(b));
        for (first, hole) in parts(&holes, w, h) {
            let (hw, hh) = hole.size();
            let solid = hole.count as f32 >= FILL * (hw * hh) as f32;
            if !other(first as usize) || !solid || !hole.has_sides() || hw * hh * 10 > w * h * 9 {
                continue;
            }
            let moved = Part {
                x: (hole.x.0 + p.x.0, hole.x.1 + p.x.0),
                y: (hole.y.0 + p.y.0, hole.y.1 + p.y.0),
                ..hole
            };
            push(&mut pictures, &panels, moved.area(&s));
        }
    }
    (panels, pictures)
}
