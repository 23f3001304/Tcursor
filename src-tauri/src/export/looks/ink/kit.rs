use super::letters::block::Room;
use super::letters::fonts::{Font, FONTS};
use super::letters::text::Style;
use super::pen::paint::{Paint, NIGHT};
use super::pen::turn::STILL;
use super::pen::{Page, Pen};
use crate::export::looks::core::clock::Clock;
use crate::export::looks::core::opts::Opts;
use crate::export::looks::core::space::{mix, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};

pub const LONG: f32 = 5.3;

// Big letters in the look's own font.
pub fn style(o: &Opts) -> Style {
    let font = FONTS[o.pick("font").min(3)];
    let (weight, track, leap) = match font {
        Font::Rounded | Font::Flex(_) => (780, -0.03, 1.08),
        Font::Classic => (700, -0.02, 1.1),
        Font::Typewriter => (700, 0.0, 1.12),
        Font::Poster => (400, 0.01, 1.16),
        Font::Italic | Font::Hand => (400, 0.0, 1.16),
    };
    Style {
        font,
        weight,
        track,
        leap,
        even: false,
    }
}

pub const fn plain(weight: u16, track: f32, leap: f32) -> Style {
    Style {
        font: Font::Rounded,
        weight,
        track,
        leap,
        even: false,
    }
}

pub const HEAD: Style = Style {
    font: Font::Rounded,
    weight: 740,
    track: -0.03,
    leap: 1.1,
    even: false,
};

pub const BODY: Style = Style {
    font: Font::Rounded,
    weight: 500,
    track: -0.012,
    leap: 1.26,
    even: false,
};

impl Page {
    pub fn wide(&self) -> bool {
        self.size[0] > self.size[1] * 1.2
    }

    pub fn mid(&self) -> [f32; 2] {
        [self.size[0] / 2.0, self.size[1] / 2.0]
    }

    // The empty space that is kept at the left and the right.
    pub fn side(&self) -> f32 {
        if self.wide() {
            self.size[0] * 0.073
        } else {
            76.0
        }
    }

    pub fn inner(&self) -> f32 {
        self.size[0] - 2.0 * self.side()
    }

    // Room for big words: the inner width and this share of the height.
    pub fn room(&self, share: f32, rows: usize) -> Room {
        Room {
            wide: self.inner(),
            high: self.size[1] * share,
            rows,
        }
    }

    // The middle of something `high` that stands in the middle, at the top or at the bottom.
    pub fn stand(&self, place: usize, high: f32) -> f32 {
        let h = self.size[1];
        let far = high / 2.0 + if self.wide() { 64.0 } else { h * 0.09 };
        match place {
            1 => (h * 0.163).max(far),
            2 => (h * 0.844).min(h - far),
            _ => h / 2.0,
        }
    }
}

// Seconds that pass at their natural speed, and how many more there are than the story needs.
pub fn real(c: &Clock) -> (f32, f32) {
    let spare = (c.len - c.long).max(0.0);
    (if spare > 0.0 { c.run } else { c.t }, spare)
}

// The time between two of `n` things that come one after the other, all within `most` seconds.
pub fn beat(each: f32, n: usize, most: f32) -> f32 {
    each.min(most / n.max(1) as f32)
}

pub fn leave(n: &Now, a: f32, b: f32) -> f32 {
    1.0 - n.c.smooth(a, b)
}

pub fn rnd(i: usize, k: f32) -> f32 {
    let x = (i as f32 * 91.7 + k * 47.3).sin() * 9341.17;
    x - x.floor()
}

// The picture steps back, gets dark and goes soft behind words that stand in its middle.
pub fn soft(n: &Now) -> State {
    if n.o.pick("place") > 0 {
        return State::default();
    }
    let e = n.c.hold(0.1, 0.9, 4.5, 5.2);
    State {
        blur: 0.02 * e,
        b: 0.66 * e,
        pose: Some(Pose {
            grow: mix(1.0, 0.92, e),
            ..FLAT
        }),
        ..State::default()
    }
}

// Words at the top or the bottom stand on the picture itself: it gets darker towards that edge.
pub fn dusk(pen: &mut Pen, place: usize, high: f32, e: f32) {
    let [w, h] = pen.page.size;
    let tall = (high + h * 0.2).max(h * 0.32).min(h);
    let (from, to, at) = match place {
        1 => (0.0, tall, [0.0, 0.0, w, tall]),
        2 => (h, h - tall, [0.0, h - tall, w, h]),
        _ => return,
    };
    // The edge stays where it is and lets go of words that have been moved away from it.
    let moved = (pen.at[4].hypot(pen.at[5]) / h * 6.0).min(1.0);
    let tone = |a: f32| (NIGHT, a * e * (1.0 - moved));
    let stops = [tone(0.78), tone(0.66), tone(0.34), tone(0.0)];
    let paint = Paint::four(stops, [0.4, 0.72], [0.0, from], [0.0, to]);
    pen.apart(|p| {
        p.at = STILL;
        p.fill(at, 0.0, paint);
    });
}

pub fn clamped(t: f32, from: f32, long: f32) -> f32 {
    ((t - from) / long.max(1e-3)).clamp(0.0, 1.0)
}

// The words of a setting.
pub fn said<'a>(n: &Now<'a>, key: &str) -> &'a str {
    n.o.words(key).trim()
}
