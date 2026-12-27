use crate::edit::words::ink::{Ink, Over};
use crate::export::looks::core::opts::rgb;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::pen::paint::{Paint, Rgb, PAPER};

pub fn tones(all: &[String]) -> Vec<Rgb> {
    let own: Vec<Rgb> = all.iter().filter_map(|t| rgb(t)).collect();
    if own.is_empty() {
        vec![PAPER]
    } else {
        own
    }
}

// The same colours as four stops a third apart, for a pattern that picks its colour from them. One colour alone
// becomes a run from its shade to its light.
pub fn ramp(all: &[Rgb], flow: f32, run: f32) -> Paint {
    let shades;
    let all = match all {
        [c] => {
            shades = [
                c.map(|v| v * 0.28),
                c.map(|v| v * 0.66),
                *c,
                blend(*c, [1.0; 3], 0.45),
            ];
            &shades[..]
        }
        _ => all,
    };
    let round = flow != 0.0;
    let stops = [0.0, 1.0, 2.0, 3.0].map(|k| (at(all, k / 3.0 + flow * run, round), 1.0));
    Paint::four(stops, [1.0 / 3.0, 2.0 / 3.0], [0.0; 2], [0.0; 2])
}

pub fn blend(a: Rgb, b: Rgb, p: f32) -> Rgb {
    std::array::from_fn(|i| mix(a[i], b[i], p))
}

pub fn tone(own: &Option<String>, usual: Rgb) -> Rgb {
    own.as_deref().and_then(rgb).unwrap_or(usual)
}

// The colour at `t` of a run of colours. One that travels goes around and begins again.
pub fn at(all: &[Rgb], t: f32, round: bool) -> Rgb {
    let n = all.len();
    if n == 1 {
        return all[0];
    }
    let x = match round {
        true => t.rem_euclid(1.0) * n as f32,
        false => t.clamp(0.0, 1.0) * (n - 1) as f32,
    };
    let i = (x.floor() as usize).min(if round { n - 1 } else { n - 2 });
    blend(all[i], all[(i + 1) % n], x - i as f32)
}

// The box a run of colours is laid over, around the letter's own middle: its middle and half its size.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub mid: [f32; 2],
    pub half: [f32; 2],
}

pub fn over(o: Over) -> usize {
    match o {
        Over::Letter => 0,
        Over::Word => 1,
        Over::Line => 2,
        Over::All => 3,
    }
}

// How a letter of this size is filled. The colours are looked up at four places along the letter, so a
// letter only knows its own part of the run.
pub fn fill(all: &[Rgb], ink: &Ink, run: f32, f: &Field, half: [f32; 2]) -> Paint {
    if all.len() == 1 {
        return Paint::from(all[0]);
    }
    let (s, c) = ink.angle.to_radians().sin_cos();
    let reach = |h: [f32; 2]| (h[0] * c.abs() + h[1] * s.abs()).max(1e-3);
    let (whole, own) = (reach(f.half), reach(half));
    let mid = -(f.mid[0] * c + f.mid[1] * s);
    let place = |along: f32| ((mid + along) / whole + 1.0) / 2.0 - run * ink.flow;
    let round = ink.flow != 0.0;
    let stop = |i: f32| (at(all, place(own * (i / 1.5 - 1.0)), round), 1.0);
    let ends = [-own, own].map(|v| [v * c, v * s]);
    Paint::four(
        [stop(0.0), stop(1.0), stop(2.0), stop(3.0)],
        [1.0 / 3.0, 2.0 / 3.0],
        ends[0],
        ends[1],
    )
}
