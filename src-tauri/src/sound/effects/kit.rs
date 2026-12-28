use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::curve::{smooth, STEP};
use crate::sound::dsp::filter::{gain, Filter, Shape};
use crate::sound::dsp::space::room::Room;
use crate::sound::dsp::stereo::{sides, Stereo};
use crate::sound::SR;

// What can be asked of a sound: its length, how many half tones higher, how strong from 0 to 1, and which
// of its takes. The same take is the same sound, sample for sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Make {
    pub secs: f32,
    pub pitch: f32,
    pub strength: f32,
    pub take: u32,
}

impl Make {
    pub fn len(&self) -> usize {
        (self.secs * SR).round() as usize
    }

    pub fn up(&self) -> f32 {
        2f32.powf(self.pitch / 12.0)
    }

    pub fn chance(&self, name: &str) -> Chance {
        Chance::of(name, self.take as u64)
    }

    // From `soft` at strength 0 to `strong` at 1.
    pub fn by(&self, soft: f32, strong: f32) -> f32 {
        soft + (strong - soft) * self.strength
    }
}

// 0 at both ends and 1 at `top`. Higher powers stay down for longer.
pub fn swell(t: f32, top: f32, rise: f32, leave: f32) -> f32 {
    if t < top {
        smooth(t / top).powf(rise)
    } else {
        smooth((1.0 - t) / (1.0 - top)).powf(leave)
    }
}

// Goes from `a` over `b` to `c`, reaching `b` at `top`. For pitches: the way is even to the ear.
pub fn over(t: f32, top: f32, [a, b, c]: [f32; 3]) -> f32 {
    let (from, to, k) = if t < top {
        (a, b, t / top)
    } else {
        (b, c, (t - top) / (1.0 - top))
    };
    from * (to / from).powf(smooth(k))
}

#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub hz: f32,
    pub q: f32,
    pub loud: f32,
    pub pan: f32,
}

// Noise whose colour, loudness and place move. `of` is asked with the way from 0 to 1.
// `wide` is how different both sides are, from 0 to 1.
pub fn blow(n: usize, chance: &mut Chance, wide: f32, of: impl Fn(f32) -> Blow) -> Stereo {
    let mut out = Stereo::silent(n);
    let (own, both) = (wide.sqrt(), (1.0 - wide).sqrt());
    let mut f = [Filter::band(1_000.0, 1.0); 4];
    let mut now = of(0.0);
    let mut was = sides(now.pan).0 * now.loud;
    let mut was_r = sides(now.pan).1 * now.loud;
    let mut i = 0;
    while i < n {
        let to = (i + STEP).min(n);
        now = of(to as f32 / n as f32);
        let shape = Shape::Band {
            hz: now.hz.clamp(20.0, 19_000.0),
            q: now.q,
        };
        f.iter_mut().for_each(|f| f.turn(shape));
        let (a, b) = sides(now.pan);
        let (a, b) = (a * now.loud, b * now.loud);
        for k in i..to {
            let p = (k - i) as f32 / STEP as f32;
            let mid = chance.both() * both;
            let (l, r) = (mid + chance.both() * own, mid + chance.both() * own);
            let l = f[0].run(l);
            let r = f[1].run(r);
            out.l[k] = f[2].run(l) * (was + (a - was) * p);
            out.r[k] = f[3].run(r) * (was_r + (b - was_r) * p);
        }
        (was, was_r) = (a, b);
        i = to;
    }
    out
}

// A line that wanders between -1 and 1, about `hz` times a second. The same for the same seed.
pub struct Wander {
    at: Vec<f32>,
    hz: f32,
}

impl Wander {
    pub fn new(chance: &mut Chance, secs: f32, hz: f32) -> Self {
        let n = (secs * hz) as usize + 3;
        Self {
            at: (0..n).map(|_| chance.both()).collect(),
            hz,
        }
    }

    pub fn at(&self, secs: f32) -> f32 {
        let x = secs.max(0.0) * self.hz;
        let i = (x as usize).min(self.at.len() - 2);
        let k = smooth(x - i as f32);
        self.at[i] + (self.at[i + 1] - self.at[i]) * k
    }
}

// Puts the sound into a room. `much` is how loud the room is beside it.
pub fn in_room(x: &mut Stereo, secs: f32, much: f32) {
    let room = Room {
        secs,
        size: (0.45 + secs * 0.25).min(1.4),
        dark: 0.55,
        before: 0.012,
        low_cut: 160.0,
    };
    let answer = room.answer(x);
    x.add(&answer, 0, much);
}

// As loud as it should be: its highest point at `peak_db`.
pub fn level(x: &mut Stereo, peak_db: f32) {
    let top = x.peak();
    if top > 1e-6 {
        x.gain(gain(peak_db) / top);
    }
}

// What still rings near the end of the block goes out over the last `part` of it, it is not cut off.
pub fn let_go(x: &mut Stereo, part: f32) {
    let n = (part * x.len() as f32) as usize;
    for side in [&mut x.l, &mut x.r] {
        for (i, v) in side.iter_mut().rev().take(n).enumerate() {
            *v *= smooth(i as f32 / n as f32);
        }
    }
}
