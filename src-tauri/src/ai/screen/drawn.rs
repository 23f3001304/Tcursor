use crate::ai::director::eyes::Frame;
use crate::ports::words::Word;

pub const INK: [u8; 3] = [40, 30, 20];
pub const PAGE: [u8; 3] = [240, 247, 250];
pub const CARD: [u8; 3] = [255, 255, 255];
pub const BLUE: [u8; 3] = [160, 110, 30];

// A page drawn from boxes in its own pixels, blue first, for tests.
pub struct Page {
    pub f: Frame,
    pub said: Vec<Vec<Word>>,
}

pub fn page(w: u32, h: u32) -> Page {
    Page {
        f: Frame::flat(w, h, PAGE),
        said: Vec::new(),
    }
}

impl Page {
    pub fn dot(&mut self, x: u32, y: u32, c: [u8; 3]) {
        let i = ((y * self.f.w + x) * 4) as usize;
        self.f.px[i..i + 3].copy_from_slice(&c);
    }

    // With corners as round as `r`.
    pub fn rect(mut self, [x, y, w, h]: [u32; 4], r: u32, c: [u8; 3]) -> Self {
        for (py, px) in (y..y + h).flat_map(|py| (x..x + w).map(move |px| (py, px))) {
            let near = |p: u32, a: u32, n: u32| {
                let p = p as f32 + 0.5;
                (a as f32 + r as f32 - p)
                    .max(p - (a + n - r) as f32)
                    .max(0.0)
            };
            if near(px, x, w).hypot(near(py, y, h)) <= r as f32 {
                self.dot(px, py, c);
            }
        }
        self
    }

    // Something with many colours, as a photo or a chart has.
    pub fn picture(mut self, [x, y, w, h]: [u32; 4]) -> Self {
        for (py, px) in (y..y + h).flat_map(|py| (x..x + w).map(move |px| (py, px))) {
            let v = (px * 7 + py * 13 + px * py) % 170;
            self.dot(px, py, [v as u8, (v / 2) as u8 + 40, 180 - v as u8]);
        }
        self
    }

    // Letters are drawn as bars, and read as the words they stand for.
    pub fn words(mut self, x: u32, y: u32, high: u32, text: &str, c: [u8; 3]) -> Self {
        let (mut at, mut line) = (x, Vec::new());
        for word in text.split(' ') {
            let wide = word.chars().count() as u32 * high / 2;
            for i in 0..word.chars().count() as u32 {
                self = self.rect([at + i * high / 2, y, (high / 4).max(1), high], 0, c);
            }
            line.push(Word {
                text: word.into(),
                x: at as f32,
                y: y as f32,
                w: wide as f32,
                h: high as f32,
            });
            at += wide + high / 3;
        }
        self.said.push(line);
        self
    }

    pub fn screen(&self) -> super::Screen {
        super::Screen::of(&self.f, &self.said)
    }
}

// A side bar with three rows, a heading, a chart and a button, as many tools look.
pub fn tool(row: u32, button: &str) -> Page {
    let on = |i: u32| if i == row { CARD } else { INK };
    let mut p = page(960, 540).rect([0, 0, 200, 540], 0, [237, 238, 236]);
    p = p.rect([12, 60 + row * 44, 176, 40], 8, INK);
    for (i, name) in ["North Pier", "Long Sand", "Lighthouse"].iter().enumerate() {
        p = p.words(24, 74 + i as u32 * 44, 12, name, on(i as u32));
    }
    let title = ["North Pier", "Long Sand", "Lighthouse"][row as usize];
    p = p
        .words(230, 30, 36, title, INK)
        .words(230, 74, 12, "High water today", INK);
    p.picture([230, 115, 700, 332])
        .rect([710, 470, 220, 46], 10, BLUE)
        .words(780, 486, 14, button, CARD)
}
