use super::cut::{self, cut_to, Axes, Cut};
use super::files::file;
use ab_glyph::{Font as _, FontRef, GlyphId};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Mutex;

// One letter: where it comes from, how wide it is and the box of its ink, in ems from the baseline, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub file: u8,
    pub id: u32,
    pub cut: Cut,
    pub wide: f32,
    pub ink: [f32; 4],
}

impl Glyph {
    pub fn empty(&self) -> bool {
        self.ink[2] <= self.ink[0] || self.ink[3] <= self.ink[1]
    }

    // The font it comes from, with its letters cut like this one.
    pub fn font(&self) -> Option<Cow<'static, FontRef<'static>>> {
        let i = self.file as usize;
        match self.cut.plain() {
            true => file(i).map(Cow::Borrowed),
            false => cut_to(i, self.cut.axes()).map(Cow::Owned),
        }
    }

    // How wide the letter is in another cut.
    pub fn wide_in(&self, a: Axes) -> f32 {
        let id = GlyphId(self.id as u16);
        let wide = |f: FontRef| f.h_advance_unscaled(id) * (1.0 / upm(&f));
        cut_to(self.file as usize, a).map_or(self.wide, wide)
    }

    // The same letter in another cut, and how wide it is without the rounding of that.
    pub fn recut(&self, a: Axes) -> Glyph {
        let (i, id) = (self.file as usize, GlyphId(self.id as u16));
        let Some(font) = cut_to(i, a) else {
            return *self;
        };
        let cut = Cut::of(a);
        Glyph {
            cut,
            wide: font.h_advance_unscaled(id) * (1.0 / upm(&font)),
            ink: known_ink(i, id, cut),
            ..*self
        }
    }
}

// The box of a letter in one cut. It takes the whole outline to know it, so it is kept.
fn known_ink(i: usize, id: GlyphId, cut: Cut) -> [f32; 4] {
    const MOST: usize = 40_000;
    type Boxes = HashMap<(usize, u16, Cut), [f32; 4]>;
    static KNOWN: Mutex<Option<Boxes>> = Mutex::new(None);
    let key = (i, id.0, cut);
    let all = || KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(b) = all().as_ref().and_then(|k| k.get(&key)) {
        return *b;
    }
    let b = cut_to(i, cut.axes()).map_or([0.0; 4], |f| ink(&f, id));
    let mut all = all();
    let all = all.get_or_insert_default();
    if all.len() >= MOST {
        all.clear();
    }
    all.insert(key, b);
    b
}

pub fn upm(font: &FontRef) -> f32 {
    font.units_per_em().unwrap_or(1000.0).max(1.0)
}

// The box of a letter's ink.
pub fn ink(font: &FontRef, id: GlyphId) -> [f32; 4] {
    let k = 1.0 / upm(font);
    font.outline(id).map_or([0.0; 4], |o| {
        let (x0, x1) = (o.bounds.min.x, o.bounds.max.x);
        let (y0, y1) = (o.bounds.min.y, o.bounds.max.y);
        [
            x0.min(x1) * k,
            -y0.max(y1) * k,
            x0.max(x1) * k,
            -y0.min(y1) * k,
        ]
    })
}

pub fn glyph(i: usize, c: char, cut: Cut) -> Option<Glyph> {
    let (cut, font) = match cut::flexes(i) {
        true => (cut, Cow::Owned(cut_to(i, cut.axes())?)),
        false => (Cut::default(), Cow::Borrowed(file(i)?)),
    };
    let font = font.as_ref();
    let id = font.glyph_id(c);
    if id.0 == 0 {
        return None;
    }
    let g = Glyph {
        file: i as u8,
        id: id.0 as u32,
        cut,
        wide: font.h_advance_unscaled(id) * (1.0 / upm(font)),
        ink: ink(font, id),
    };
    let sound = g.wide.is_finite() && g.ink.iter().all(|v| v.abs() < 8.0);
    let drawn = !g.empty() || c.is_whitespace();
    (sound && drawn).then_some(g)
}

// How much closer two letters of one font stand, in ems.
pub fn kern(a: &Glyph, b: &Glyph) -> f32 {
    if a.file != b.file || a.cut != b.cut {
        return 0.0;
    }
    let near = |f: &FontRef| {
        let [a, b] = [a, b].map(|g| GlyphId(g.id as u16));
        f.kern_unscaled(a, b) / upm(f)
    };
    a.font().map_or(0.0, |f| near(&f)).clamp(-0.5, 0.5)
}
