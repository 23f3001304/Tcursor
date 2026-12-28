// A picture of RGBA pixels, the opacity not in the colours.
#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

impl Pixels {
    pub fn new(w: usize, h: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> Self {
        let all = (0..w * h).flat_map(|i| at(i % w, i / w));
        Self {
            w,
            h,
            data: all.collect(),
        }
    }

    pub fn read(png: &[u8]) -> Option<Self> {
        let mut d = png::Decoder::new(png);
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().ok()?;
        let mut data = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut data).ok()?;
        data.truncate(info.buffer_size());
        let data = match info.color_type {
            png::ColorType::Rgba => data,
            png::ColorType::Rgb => {
                let all = data.chunks_exact(3);
                all.flat_map(|c| [c[0], c[1], c[2], 255]).collect()
            }
            png::ColorType::GrayscaleAlpha => {
                let all = data.chunks_exact(2);
                all.flat_map(|c| [c[0], c[0], c[0], c[1]]).collect()
            }
            _ => data.iter().flat_map(|v| [*v, *v, *v, 255]).collect(),
        };
        let (w, h) = (info.width as usize, info.height as usize);
        (w > 0 && h > 0).then_some(Self { w, h, data })
    }

    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let written = e
            .write_header()
            .and_then(|mut w| w.write_image_data(&self.data));
        written.map(|()| out).unwrap_or_default()
    }

    pub fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.w + x) * 4;
        [0, 1, 2, 3].map(|k| self.data[i + k])
    }

    pub fn part(&self, [x, y]: [usize; 2], [w, h]: [usize; 2]) -> Self {
        Self::new(w, h, |px, py| self.at(x + px, y + py))
    }

    // Whether anything can be seen through.
    pub fn open(&self) -> bool {
        self.data.chunks_exact(4).any(|c| c[3] < 250)
    }

    // On a plain ground, for a program that knows no opacity.
    pub fn on(&self, ground: u8) -> Self {
        let mut out = self.clone();
        for c in out.data.chunks_exact_mut(4) {
            let a = c[3] as u32;
            let over = |v: u8| ((v as u32 * a + ground as u32 * (255 - a) + 127) / 255) as u8;
            (c[0], c[1], c[2], c[3]) = (over(c[0]), over(c[1]), over(c[2]), 255);
        }
        out
    }

    // Stretched to a size, for a picture that came back a little larger or smaller than it was asked for.
    pub fn sized(&self, [w, h]: [usize; 2]) -> Self {
        if [w, h] == [self.w, self.h] {
            return self.clone();
        }
        let place = |v: usize, n: usize, own: usize| {
            let at = (v as f32 + 0.5) * own as f32 / n as f32 - 0.5;
            let at = at.clamp(0.0, (own - 1) as f32);
            (at as usize, (at as usize + 1).min(own - 1), at.fract())
        };
        Self::new(w, h, |x, y| {
            let ((x0, x1, u), (y0, y1, v)) = (place(x, w, self.w), place(y, h, self.h));
            let all = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| self.at(x, y));
            [0, 1, 2, 3].map(|k| {
                let c = all.map(|c| c[k] as f32);
                let row = |i: usize| c[i] * (1.0 - u) + c[i + 1] * u;
                (row(0) * (1.0 - v) + row(2) * v).round() as u8
            })
        })
    }

    // Small enough to fit into a square, each pixel the mean of those it stands for.
    pub fn small(&self, side: usize) -> Self {
        let long = self.w.max(self.h);
        if long <= side {
            return self.clone();
        }
        let to = |v: usize| (v * side / long).max(1);
        let (w, h) = (to(self.w), to(self.h));
        Self::new(w, h, |x, y| {
            let xs = x * self.w / w..((x + 1) * self.w / w).max(x * self.w / w + 1);
            let mut sum = [0u32; 4];
            let mut n = 0;
            for py in y * self.h / h..((y + 1) * self.h / h).max(y * self.h / h + 1) {
                for px in xs.clone() {
                    let c = self.at(px, py).map(u32::from);
                    (0..3).for_each(|k| sum[k] += c[k] * c[3]);
                    sum[3] += c[3];
                    n += 1;
                }
            }
            let tone = |v: u32| ((v + sum[3] / 2) / sum[3].max(1)) as u8;
            [
                tone(sum[0]),
                tone(sum[1]),
                tone(sum[2]),
                ((sum[3] + n / 2) / n) as u8,
            ]
        })
    }
}
