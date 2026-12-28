use super::light::tone::log2;
use super::scene::Picture;

// A picture on a body is never looked at with more spots than this for one pixel.
const MOST: usize = 8;

impl Picture {
    // Red, green, blue and opacity for each pixel, row by row from the top. None when the size is
    // wrong.
    pub fn new(size: [u32; 2], data: Vec<u8>) -> Option<Picture> {
        let whole = (size[0] as usize)
            .checked_mul(size[1] as usize)?
            .checked_mul(4)?;
        (whole > 0 && data.len() == whole).then(|| Picture {
            size,
            data,
            alone: false,
            smaller: Default::default(),
        })
    }

    // The same picture for something that shows it once, such as a card: what is looked at beyond its ends is its
    // edge, and not its other side.
    pub fn alone(self) -> Picture {
        Picture {
            alone: true,
            ..self
        }
    }

    fn copies(&self) -> &[Copy] {
        self.smaller.get_or_init(|| {
            let mut all: Vec<Copy> = vec![];
            loop {
                let next = match all.last() {
                    None => half(self.size, &self.data),
                    Some(c) if c.size == [1, 1] => break,
                    Some(c) => half(c.size, &c.data),
                };
                all.push(next);
            }
            all
        })
    }

    fn one(&self, level: usize, uv: [f32; 2]) -> [f32; 4] {
        let (size, data) = match level {
            0 => (self.size, &self.data),
            l => {
                let c = &self.copies()[(l - 1).min(self.copies().len() - 1)];
                (c.size, &c.data)
            }
        };
        let at = |i: usize| {
            let n = size[i] as f32;
            let within = match self.alone {
                true => uv[i].clamp(0.0, 1.0),
                false => uv[i] - uv[i].floor(),
            };
            let v = within * n - 0.5;
            let low = v.floor();
            let wrap = |v: f32| match self.alone {
                true => v.clamp(0.0, n - 1.0) as usize,
                false => (v as i64).rem_euclid(size[i] as i64) as usize,
            };
            (wrap(low), wrap(low + 1.0), v - low)
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (at(0), at(1));
        let get = |x: usize, y: usize| {
            let i = (y * size[0] as usize + x) * 4;
            [0, 1, 2, 3].map(|c| data[i + c] as f32)
        };
        let (a, b, c, d) = (get(x0, y0), get(x1, y0), get(x0, y1), get(x1, y1));
        [0, 1, 2, 3].map(|i| {
            let (above, below) = (a[i] + (b[i] - a[i]) * fx, c[i] + (d[i] - c[i]) * fx);
            (above + (below - above) * fy) / 255.0
        })
    }

    // The colour at `uv`, where one pixel of the result goes over `across` and `down` of the
    // picture. It repeats beyond its ends, unless it is `alone`.
    pub fn colour(&self, uv: [f32; 2], across: [f32; 2], down: [f32; 2]) -> [f32; 4] {
        if !uv.iter().chain(&across).chain(&down).all(|v| v.is_finite()) || self.size[0] == 0 {
            return [0.0; 4];
        }
        let far = |d: [f32; 2]| (d[0] * self.size[0] as f32).hypot(d[1] * self.size[1] as f32);
        let (a, b) = (far(across), far(down));
        let (long, wide, short) = if a > b { (across, a, b) } else { (down, b, a) };
        let n = (wide / short.max(1.0)).ceil().clamp(1.0, MOST as f32);
        let level = log2((wide / n).max(1.0)).min(14.0);
        let (l, t) = (level as usize, level.fract());
        let mut all = [0.0f32; 4];
        for i in 0..n as usize {
            let k = (i as f32 + 0.5) / n - 0.5;
            let at = [uv[0] + long[0] * k, uv[1] + long[1] * k];
            let near = self.one(l, at);
            let c = match t > 0.01 {
                true => {
                    let far = self.one(l + 1, at);
                    [0, 1, 2, 3].map(|i| near[i] + (far[i] - near[i]) * t)
                }
                false => near,
            };
            (0..4).for_each(|i| all[i] += c[i] / n);
        }
        all
    }
}

// A smaller copy of a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Copy {
    size: [u32; 2],
    data: Vec<u8>,
}

fn half(size: [u32; 2], data: &[u8]) -> Copy {
    let to = size.map(|v| (v / 2).max(1));
    let mut out = Vec::with_capacity(to[0] as usize * to[1] as usize * 4);
    for y in 0..to[1] {
        for x in 0..to[0] {
            let at = |dx: u32, dy: u32| {
                let (x, y) = ((x * 2 + dx).min(size[0] - 1), (y * 2 + dy).min(size[1] - 1));
                (y as usize * size[0] as usize + x as usize) * 4
            };
            let all = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
            for c in 0..4 {
                let sum: u32 = all.iter().map(|i| data[i + c] as u32).sum();
                out.push(((sum + 2) / 4) as u8);
            }
        }
    }
    Copy {
        size: to,
        data: out,
    }
}
