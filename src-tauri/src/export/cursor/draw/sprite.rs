use std::sync::Arc;

struct Level {
    px: Vec<[f32; 4]>,
    w: usize,
    h: usize,
}

pub struct Art {
    levels: Vec<Level>,
    // The texel box that holds everything visible: x0, y0, x1, y1.
    pub ink: [f32; 4],
}

// Anything clearer than this is the shadow, or the edge that melts into it: it stays dark.
const SOLID: u8 = 250;

pub struct CursorSprite {
    pub bgra: Vec<u8>,
    pub w: u32,
    pub h: u32,
    pub hot: (f32, f32),
    pub canvas_h: u32,
    pub art: Arc<Art>,
}

pub fn decode_sprite(png: &[u8], hot: (f32, f32)) -> Option<CursorSprite> {
    let (bgra, w, h, hot, canvas_h) = crate::export::pipeline::ffio::decode_cursor(png, hot)?;
    Some(CursorSprite::new(bgra, w, h, hot, canvas_h))
}

fn whole(bgra: &[u8], w: u32, h: u32) -> Level {
    let px = bgra
        .chunks_exact(4)
        .map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, a]
        })
        .collect();
    Level {
        px,
        w: w as usize,
        h: h as usize,
    }
}

fn halved(l: &Level) -> Level {
    let (w, h) = (l.w.div_ceil(2), l.h.div_ceil(2));
    let mut px = vec![[0.0f32; 4]; w * h];
    for (i, p) in l.px.iter().enumerate() {
        let at = &mut px[(i / l.w / 2) * w + (i % l.w) / 2];
        for c in 0..4 {
            at[c] += p[c] * 0.25;
        }
    }
    Level { px, w, h }
}

fn ink_of(l: &Level) -> [f32; 4] {
    let mut r = [f32::MAX, f32::MAX, 0.0, 0.0];
    for (i, _) in l.px.iter().enumerate().filter(|(_, p)| p[3] > 0.0) {
        let (x, y) = ((i % l.w) as f32, (i / l.w) as f32);
        r = [
            r[0].min(x),
            r[1].min(y),
            r[2].max(x + 1.0),
            r[3].max(y + 1.0),
        ];
    }
    r
}

impl Art {
    fn new(bgra: &[u8], w: u32, h: u32) -> Self {
        let mut levels = vec![whole(bgra, w, h)];
        while let Some(l) = levels.last().filter(|l| l.w.max(l.h) > 8) {
            let next = halved(l);
            levels.push(next);
        }
        Self {
            ink: ink_of(&levels[0]),
            levels,
        }
    }

    // The sprite's premultiplied colour around the texel point `at`, averaged over `foot` texels a
    // side: a tent as wide as the output pixel, never narrower than one texel.
    pub fn sample(&self, at: (f32, f32), foot: (f32, f32)) -> [f32; 4] {
        let down = foot.0.min(foot.1).max(1.0).log2().floor() as usize;
        let down = down.min(self.levels.len() - 1);
        let (l, k) = (&self.levels[down], 1.0 / (1 << down) as f32);
        let (x, y) = (at.0 * k - 0.5, at.1 * k - 0.5);
        let (rx, ry) = ((foot.0 * k).max(1.0), (foot.1 * k).max(1.0));
        let (mut sum, mut total) = ([0.0f32; 4], 0.0f32);
        for j in (y - ry).ceil() as i32..=(y + ry).floor() as i32 {
            let wy = 1.0 - (j as f32 - y).abs() / ry;
            for i in (x - rx).ceil() as i32..=(x + rx).floor() as i32 {
                let w = wy * (1.0 - (i as f32 - x).abs() / rx);
                total += w;
                if w <= 0.0 || i < 0 || j < 0 || i >= l.w as i32 || j >= l.h as i32 {
                    continue;
                }
                let p = l.px[j as usize * l.w + i as usize];
                for c in 0..4 {
                    sum[c] += p[c] * w;
                }
            }
        }
        match total > 0.0 {
            true => sum.map(|v| v / total),
            false => [0.0; 4],
        }
    }
}

impl CursorSprite {
    pub fn new(bgra: Vec<u8>, w: u32, h: u32, hot: (f32, f32), canvas_h: u32) -> Self {
        let art = Arc::new(Art::new(&bgra, w, h));
        Self {
            bgra,
            w,
            h,
            hot,
            canvas_h,
            art,
        }
    }

    pub fn invert(&mut self) {
        for p in self.bgra.chunks_exact_mut(4) {
            let solid = p[3] >= SOLID;
            for c in &mut p[..3] {
                *c = if solid { 255 - *c } else { 0 };
            }
        }
        let bgra = std::mem::take(&mut self.bgra);
        *self = Self::new(bgra, self.w, self.h, self.hot, self.canvas_h);
    }
}
