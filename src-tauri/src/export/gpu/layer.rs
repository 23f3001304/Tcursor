pub struct Layer {
    px: Vec<u8>,
    w: u32,
    h: u32,
    rect: Option<[u32; 4]>,
    rev: u64,
}

impl Layer {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            px: Vec::new(),
            w,
            h,
            rect: None,
            rev: 0,
        }
    }

    pub fn rect(&self) -> Option<[u32; 4]> {
        self.rect
    }

    pub fn rev(&self) -> u64 {
        self.rev
    }

    pub fn px(&self) -> &[u8] {
        &self.px
    }

    pub fn clear(&mut self) {
        if let Some([x0, y0, x1, y1]) = self.rect.take() {
            for y in y0..y1 {
                let row = (y * self.w) as usize * 4;
                self.px[row + x0 as usize * 4..row + x1 as usize * 4].fill(0);
            }
            self.rev += 1;
        }
    }

    // INVARIANT: `f` paints premultiplied "over", alpha included, and returns the box it painted in:
    // whatever lies outside that box is neither shown nor wiped before the next paint.
    pub fn paint(&mut self, f: impl FnOnce(&mut [u8], u32, u32) -> Option<[u32; 4]>) {
        self.clear();
        if self.px.is_empty() {
            self.px = vec![0; (self.w * self.h * 4) as usize];
        }
        self.rect = f(&mut self.px, self.w, self.h);
        self.rev += 1;
    }

    pub fn blend_onto(&self, out: &mut [u8]) {
        let Some([x0, y0, x1, y1]) = self.rect else {
            return;
        };
        for y in y0..y1 {
            let row = (y * self.w) as usize * 4;
            let span = row + x0 as usize * 4..row + x1 as usize * 4;
            for (d, s) in out[span.clone()]
                .chunks_exact_mut(4)
                .zip(self.px[span].chunks_exact(4))
            {
                let keep = 255 - s[3] as u32;
                for c in 0..4 {
                    d[c] = (s[c] as u32 + (d[c] as u32 * keep + 127) / 255).min(255) as u8;
                }
            }
        }
    }
}

pub fn used(px: &[u8], w: u32, h: u32) -> Option<[u32; 4]> {
    let lit = |p: &[u8]| p[3] != 0;
    let mut r: Option<[u32; 4]> = None;
    for (y, line) in (0..h).zip(px.chunks_exact(w as usize * 4)) {
        let Some(a) = line.chunks_exact(4).position(lit) else {
            continue;
        };
        let b = line.chunks_exact(4).rposition(lit).unwrap_or(a) as u32 + 1;
        r = Some(match r {
            Some([x0, y0, x1, _]) => [x0.min(a as u32), y0, x1.max(b), y + 1],
            None => [a as u32, y, b, y + 1],
        });
    }
    r
}

#[cfg(test)]
#[path = "layer_tests.rs"]
mod tests;
