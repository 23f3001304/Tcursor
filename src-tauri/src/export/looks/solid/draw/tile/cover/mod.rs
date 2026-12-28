mod moving;
mod slice;

use super::super::view::Face;
use super::WIDE;

pub use moving::moving;
pub use slice::Slice;

pub const SPOTS: usize = 16;
// One bit for each spot.
pub type Mask = u16;
pub const NONE: u32 = u32::MAX;
// Not one face alone over the whole pixel.
const SOME: u32 = u32::MAX - 1;

// Where in a pixel is looked at, from its middle: no two of them in one row or column.
pub const AT: [[f32; 2]; SPOTS] = [
    [0.0625, 0.0625],
    [-0.0625, -0.1875],
    [-0.1875, 0.125],
    [0.25, -0.0625],
    [-0.3125, -0.125],
    [0.125, 0.3125],
    [0.3125, 0.1875],
    [0.1875, -0.3125],
    [-0.125, 0.375],
    [0.0, -0.4375],
    [-0.25, -0.375],
    [-0.375, 0.25],
    [-0.5, 0.0],
    [0.4375, -0.25],
    [0.375, 0.4375],
    [-0.4375, -0.5],
];
const FURTHEST: f32 = 0.5;

// A see-through face over a pixel.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub pixel: u32,
    pub mask: Mask,
    pub face: u32,
    pub deep: f32,
}

// What is seen at the spots of one pixel, and how near it is.
type Spots = ([u32; SPOTS], [f32; SPOTS]);

// Which face is seen at every spot of a tile. INVARIANT: `spots` only counts where `one` is SOME.
#[derive(Default)]
pub struct Cover {
    one: Vec<u32>,
    // The least and the most depth in a pixel.
    ends: Vec<[f32; 2]>,
    spots: Vec<Spots>,
    layers: Vec<Layer>,
    slice: Slice,
}

// How deep a face is at every spot of a pixel, and which spots lie in it.
fn deep(f: &Face, [px, py]: [f32; 2]) -> ([f32; SPOTS], Mask) {
    let e = f.sides.map(|s| s[0] * px + s[1] * py + s[2]);
    let mid = f.middle([px, py]);
    let (mut z, mut mask) = ([0.0f32; SPOTS], 0);
    for (s, a) in AT.iter().enumerate() {
        let w0 = e[0] + (f.sides[0][0] * a[0] + f.sides[0][1] * a[1]);
        let w1 = e[1] + (f.sides[1][0] * a[0] + f.sides[1][1] * a[1]);
        let w2 = e[2] + (f.sides[2][0] * a[0] + f.sides[2][1] * a[1]);
        if (w0 >= 0.0) & (w1 >= 0.0) & (w2 >= 0.0) {
            mask |= 1 << s;
            let flat = mid + (f.deep[0] * a[0] + f.deep[1] * a[1]);
            z[s] = flat.max(f.depths[0]).min(f.depths[1]);
            if f.bulge > 0.0 {
                z[s] += f.round[0] * w1 * w2 + f.round[1] * w2 * w0 + f.round[2] * w0 * w1;
            }
        }
    }
    (z, mask)
}

fn ends(near: &[f32; SPOTS]) -> [f32; 2] {
    near.iter()
        .fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(*v), hi.max(*v)])
}

impl Cover {
    pub fn clear(&mut self, slice: Slice) {
        self.slice = slice;
        self.one.clear();
        self.one.resize(WIDE * WIDE, NONE);
        self.ends.clear();
        self.ends.resize(WIDE * WIDE, [f32::MIN; 2]);
        self.spots
            .resize(WIDE * WIDE, ([NONE; SPOTS], [0.0; SPOTS]));
        self.layers.clear();
    }

    // Calls `on` for each pixel that a face may touch, with whether it covers all of it.
    fn each(
        &mut self,
        f: &Face,
        from: [usize; 2],
        mut on: impl FnMut(&mut Self, usize, [f32; 2], bool),
    ) {
        let ends = |i: usize| {
            let lo = f.room[i] - from[i] as f32 - 0.5 - FURTHEST;
            let hi = f.room[i + 2] - from[i] as f32 - 0.5 + FURTHEST;
            (lo.ceil().max(0.0), hi.floor().min(WIDE as f32 - 1.0))
        };
        let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
        if !(x0 <= x1 && y0 <= y1) {
            return;
        }
        let most = f.sides.map(|s| (s[0].abs() + s[1].abs()) * FURTHEST);
        for y in y0 as usize..=y1 as usize {
            let py = (from[1] + y) as f32 + 0.5;
            for x in x0 as usize..=x1 as usize {
                let px = (from[0] + x) as f32 + 0.5;
                let e = f.sides.map(|s| s[0] * px + s[1] * py + s[2]);
                if e[0] + most[0] < 0.0 || e[1] + most[1] < 0.0 || e[2] + most[2] < 0.0 {
                    continue;
                }
                let whole = e[0] >= most[0] && e[1] >= most[1] && e[2] >= most[2];
                on(self, y * WIDE + x, [px, py], whole);
            }
        }
    }

    // The spots of a pixel around `m`, each with what is seen there so far.
    fn opened<'a>(
        &mut self,
        at: usize,
        m: [f32; 2],
        face: &impl Fn(u32) -> &'a Face,
    ) -> &mut Spots {
        let all = &mut self.spots[at];
        match self.one[at] {
            SOME => {}
            NONE => *all = ([NONE; SPOTS], [f32::MIN; SPOTS]),
            was => *all = ([was; SPOTS], deep(face(was), m).0),
        }
        self.one[at] = SOME;
        all
    }

    // Lays a solid face. The nearest is seen, and of two at one depth the `first`. `face` gives the ones
    // that lie here already.
    pub fn lay<'a>(
        &mut self,
        f: &Face,
        id: u32,
        from: [usize; 2],
        face: impl Fn(u32) -> &'a Face,
        first: impl Fn(u32, u32) -> bool,
    ) {
        let off = (f.deep[0].abs() + f.deep[1].abs()) * FURTHEST;
        self.each(f, from, |c, at, m, whole| {
            let mid = f.middle(m);
            let hi = (mid + off).min(f.depths[1]) + f.bulge;
            let [low, high] = c.ends[at];
            if hi < low || !c.slice.has(f, mid) {
                return;
            }
            let lo = (mid - off).max(f.depths[0]) - f.bulge;
            if whole && lo > high {
                (c.one[at], c.ends[at]) = (id, [lo, hi]);
                return;
            }
            let (z, mask) = deep(f, m);
            if mask == 0 {
                return;
            }
            let (ids, near) = c.opened(at, m, &face);
            for s in 0..SPOTS {
                let own = mask >> s & 1 == 1;
                if own && (z[s] > near[s] || z[s] == near[s] && first(id, ids[s])) {
                    (near[s], ids[s]) = (z[s], id);
                }
            }
            c.ends[at] = ends(near);
        });
    }

    // How near each spot of a pixel is seen.
    fn depths<'a>(&self, at: usize, m: [f32; 2], face: &impl Fn(u32) -> &'a Face) -> [f32; SPOTS] {
        match self.one[at] {
            NONE => [f32::MIN; SPOTS],
            SOME => self.spots[at].1,
            was => deep(face(was), m).0,
        }
    }

    // Lays a see-through face. INVARIANT: only after every solid one.
    pub fn over<'a>(
        &mut self,
        f: &Face,
        id: u32,
        from: [usize; 2],
        face: impl Fn(u32) -> &'a Face,
    ) {
        self.each(f, from, |c, at, m, _| {
            let mid = f.middle(m);
            let mid = mid.max(f.depths[0]).min(f.depths[1]);
            if mid <= c.ends[at][0] || !c.slice.has(f, mid) {
                return;
            }
            let (_, mut mask) = deep(f, m);
            let near = c.depths(at, m, &face);
            for s in (0..SPOTS).filter(|s| mid <= near[*s]) {
                mask &= !(1 << s);
            }
            if mask != 0 {
                c.layers.push(Layer {
                    pixel: at as u32,
                    mask,
                    face: id,
                    deep: mid,
                });
            }
        });
    }

    // How deep the nearest solid thing in a pixel is. None when there is none.
    pub fn nearest(&self, pixel: usize) -> Option<f32> {
        (self.one[pixel] != NONE).then_some(self.ends[pixel][1])
    }

    // INVARIANT: to be called once after every face of the tile is laid, before `through`. The layers go
    // from far to near.
    pub fn order(&mut self) {
        self.layers.sort_unstable_by(|a, b| {
            let deep = a.deep.total_cmp(&b.deep);
            a.pixel.cmp(&b.pixel).then(deep).then(a.face.cmp(&b.face))
        });
    }

    // The one face over a whole pixel, NONE when nothing is there. No answer when there are several.
    pub fn one(&self, pixel: usize) -> Option<u32> {
        match self.one[pixel] {
            SOME => {
                let ids = &self.spots[pixel].0;
                ids.iter().all(|v| *v == ids[0]).then_some(ids[0])
            }
            id => Some(id),
        }
    }

    pub fn ids(&self, pixel: usize) -> [u32; SPOTS] {
        match self.one[pixel] {
            SOME => self.spots[pixel].0,
            id => [id; SPOTS],
        }
    }

    pub fn seen_through(&self) -> bool {
        !self.layers.is_empty()
    }

    pub fn through(&self, pixel: usize) -> &[Layer] {
        let p = pixel as u32;
        let from = self.layers.partition_point(|l| l.pixel < p);
        let n = self.layers[from..]
            .iter()
            .take_while(|l| l.pixel == p)
            .count();
        &self.layers[from..from + n]
    }
}
