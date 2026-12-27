use super::super::view::Face;
use super::WIDE;

pub const SPOTS: usize = 16;
// One bit for each spot.
pub type Mask = u16;
pub const NONE: u32 = u32::MAX;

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

// Which face is seen at every spot of a tile.
#[derive(Default)]
pub struct Cover {
    pub ids: Vec<[u32; SPOTS]>,
    near: Vec<[f32; SPOTS]>,
    layers: Vec<Layer>,
}

impl Cover {
    pub fn clear(&mut self) {
        self.ids.clear();
        self.ids.resize(WIDE * WIDE, [NONE; SPOTS]);
        self.near.clear();
        self.near.resize(WIDE * WIDE, [f32::MIN; SPOTS]);
        self.layers.clear();
    }

    pub fn lay(&mut self, f: &Face, id: u32, from: [usize; 2], clear: bool) {
        let ends = |i: usize| {
            let lo = f.room[i] - from[i] as f32 - 0.5 - FURTHEST;
            let hi = f.room[i + 2] - from[i] as f32 - 0.5 + FURTHEST;
            (lo.ceil().max(0.0), hi.floor().min(WIDE as f32 - 1.0))
        };
        let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
        if !(x0 <= x1 && y0 <= y1) {
            return;
        }
        let off = f.sides.map(|s| AT.map(|a| s[0] * a[0] + s[1] * a[1]));
        let most = f.sides.map(|s| (s[0].abs() + s[1].abs()) * FURTHEST);
        let curved = f.round.iter().any(|r| *r != 0.0);
        let deeper = AT.map(|a| f.deep[0] * a[0] + f.deep[1] * a[1]);
        for y in y0 as usize..=y1 as usize {
            let py = (from[1] + y) as f32 + 0.5;
            for x in x0 as usize..=x1 as usize {
                let px = (from[0] + x) as f32 + 0.5;
                let e = f.sides.map(|s| s[0] * px + s[1] * py + s[2]);
                if (0..3).any(|i| e[i] + most[i] < 0.0) {
                    continue;
                }
                let deep = f.deep[0] * px + f.deep[1] * py + f.deep[2];
                let at = y * WIDE + x;
                let near = &mut self.near[at];
                let mut hit = [false; SPOTS];
                let mut z = [0.0f32; SPOTS];
                for s in 0..SPOTS {
                    let w = [e[0] + off[0][s], e[1] + off[1][s], e[2] + off[2][s]];
                    z[s] = (deep + deeper[s]).clamp(f.depths[0], f.depths[1]);
                    if curved {
                        z[s] += f.round[0] * w[1] * w[2]
                            + f.round[1] * w[2] * w[0]
                            + f.round[2] * w[0] * w[1];
                    }
                    let inside = (w[0] >= 0.0) & (w[1] >= 0.0) & (w[2] >= 0.0);
                    hit[s] = inside & (z[s] > near[s]);
                }
                if clear {
                    let mask = (0..SPOTS).fold(0, |m, s| m | (hit[s] as Mask) << s);
                    if mask != 0 {
                        self.layers.push(Layer {
                            pixel: at as u32,
                            mask,
                            face: id,
                            deep: deep.clamp(f.depths[0], f.depths[1]),
                        });
                    }
                    continue;
                }
                let ids = &mut self.ids[at];
                for s in 0..SPOTS {
                    near[s] = if hit[s] { z[s] } else { near[s] };
                    ids[s] = if hit[s] { id } else { ids[s] };
                }
            }
        }
    }

    // INVARIANT: to be called once after every face of the tile is laid, before `through`. Layers
    // behind something solid that was laid later are taken out here, and the rest goes from far to
    // near.
    pub fn order(&mut self) {
        let near = &self.near;
        self.layers.retain_mut(|l| {
            let n = &near[l.pixel as usize];
            l.mask &= (0..SPOTS).fold(0, |m, s| m | ((l.deep > n[s]) as Mask) << s);
            l.mask != 0
        });
        self.layers.sort_unstable_by(|a, b| {
            let deep = a.deep.total_cmp(&b.deep);
            a.pixel.cmp(&b.pixel).then(deep).then(a.face.cmp(&b.face))
        });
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
