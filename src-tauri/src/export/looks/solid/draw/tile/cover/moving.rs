use super::super::super::view::{plane, Face, Spot, Way};
use super::super::WIDE;
use super::{Cover, Layer, AT, NONE, SPOTS};

// What goes further than this many pixels to each side is looked at at other times by four neighbouring pixels, so
// that its edge gets more steps than a pixel has spots.
const FAST: f32 = 5.0;

// How much later than it could be each of four neighbouring pixels looks at something fast.
const LATE: [f32; 4] = [0.125, 0.625, 0.875, 0.375];

fn is_fast(ways: &[Way; 3]) -> bool {
    ways.iter().any(|w| w[0].abs() + w[1].abs() > FAST)
}

// When a spot is looked at, from -1 to 1. `late` is how much later than it could be, 0 to 1.
fn time(spot: usize, late: f32) -> f32 {
    ((spot * 7 % SPOTS) as f32 + late) / SPOTS as f32 * 2.0 - 1.0
}

// When the pixel around `m` looks at a face with one of its spots.
pub fn when(ways: &[Way; 3], spot: usize, m: [f32; 2]) -> f32 {
    let [x, y] = m.map(|v| v as usize % 2);
    let late = if is_fast(ways) { LATE[y * 2 + x] } else { 0.5 };
    time(spot, late)
}

// The corners of a face at that time.
pub fn moved(spots: [Spot; 3], ways: &[Way; 3], t: f32) -> [Spot; 3] {
    std::array::from_fn(|c| Spot {
        x: spots[c].x + ways[c][0] * t,
        y: spots[c].y + ways[c][1] * t,
        deep: spots[c].deep + ways[c][2] * t,
        ..spots[c]
    })
}

// Calls `on` with the pixel, its middle, the spot and the depth wherever a moving face is seen in a tile.
fn seen((spots, ways): Moving, from: [usize; 2], mut on: impl FnMut(usize, [f32; 2], usize, f32)) {
    let fast = is_fast(&ways);
    let step = if fast { 2 } else { 1 };
    let late = if fast { LATE } else { [0.5; 4] };
    for i in 0..SPOTS * step * step {
        let (s, pixel) = (i / (step * step), i % (step * step));
        let t = time(s, late[pixel]);
        let own = moved(spots, &ways, t);
        let at = own.map(|s| [s.x, s.y]);
        // A face as thin as a hair is no plane that could be followed beyond its ends.
        let (near, far) = own.iter().fold((f32::MIN, f32::MAX), |(near, far), s| {
            (near.max(s.deep), far.min(s.deep))
        });
        let off = AT[s];
        // The first and the last of these pixels whose spot may lie in it.
        let ends = |k: usize| {
            let lo = at.iter().fold(f32::MAX, |v, p| v.min(p[k]));
            let hi = at.iter().fold(f32::MIN, |v, p| v.max(p[k]));
            let to = |v: f32| v - from[k] as f32 - 0.5 - off[k];
            let odd = [pixel % 2, pixel / 2][k];
            let first = to(lo).ceil().max(0.0) as usize;
            let last = to(hi).floor().min(WIDE as f32 - 1.0);
            (first + (first + odd) % step, (last + 1.0).max(0.0) as usize)
        };
        let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        let Some((sides, deep, _)) = plane(own) else {
            continue;
        };
        for y in (y0..y1).step_by(step) {
            for x in (x0..x1).step_by(step) {
                let m = [from[0] + x, from[1] + y].map(|v| v as f32 + 0.5);
                let at = |p: &[f32; 3]| p[0] * (m[0] + off[0]) + p[1] * (m[1] + off[1]) + p[2];
                if sides.iter().all(|s| at(s) >= 0.0) {
                    on(y * WIDE + x, m, s, at(&deep).max(far).min(near));
                }
            }
        }
    }
}

// The corners of a face on the picture and their ways.
pub type Moving = ([Spot; 3], [Way; 3]);

impl Cover {
    // Lays a solid face that moves while the picture is shown.
    pub fn moved<'a>(
        &mut self,
        f: Moving,
        id: u32,
        from: [usize; 2],
        face: impl Fn(u32) -> &'a Face,
    ) {
        let own = face(id);
        seen(f, from, |at, m, s, z| {
            if z <= self.ends[at][0] || !self.slice.has(own, own.middle(m)) {
                return;
            }
            let (ids, near) = self.opened(at, m, &face);
            if z > near[s] {
                (near[s], ids[s]) = (z, id);
                self.ends[at][1] = self.ends[at][1].max(z);
            }
        });
    }

    // Lays a see-through one. INVARIANT: only after every solid one.
    pub fn moved_over<'a>(
        &mut self,
        f: Moving,
        id: u32,
        from: [usize; 2],
        face: impl Fn(u32) -> &'a Face,
    ) {
        let (flat, first) = (face(id), self.layers.len());
        seen(f, from, |at, m, s, z| {
            if z <= self.depths(at, m, &face)[s] || !self.slice.has(flat, flat.middle(m)) {
                return;
            }
            if self.open[at] == NONE {
                self.open[at] = self.layers.len() as u32;
                self.layers.push(Layer {
                    pixel: at as u32,
                    mask: 0,
                    face: id,
                    deep: z,
                    each: self.each.len() as u32,
                });
                self.each.push([f32::MIN; SPOTS]);
            }
            let l = &mut self.layers[self.open[at] as usize];
            // It counts as deep as its nearest spot.
            (l.mask, l.deep) = (l.mask | 1 << s, l.deep.max(z));
            self.each[l.each as usize][s] = z;
        });
        for l in &self.layers[first..] {
            self.open[l.pixel as usize] = NONE;
        }
    }
}
