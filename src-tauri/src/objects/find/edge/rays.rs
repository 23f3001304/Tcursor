use super::Plane;
use rayon::prelude::*;

const WAYS: usize = 8;
// Between two ways, the ways of neighbouring points are turned by a part of it, so that together they look
// everywhere.
const TURNS: usize = 8;

// Whether a point is surely outside of the object, surely inside, or may be both.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Out,
    In,
    Open,
}

type Tone = [f32; 3];

// A colour of one side, and how far away it was found.
#[derive(Clone, Copy, Default)]
struct Seen {
    tone: Tone,
    far: f32,
}

fn less(a: Tone, b: Tone) -> Tone {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Tone, b: Tone) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn smooth(lo: f32, hi: f32, v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ways(x: usize, y: usize) -> [(f32, f32); WAYS] {
    let step = std::f32::consts::TAU / WAYS as f32;
    let turn = ((x * 3 + y * 5) % TURNS) as f32 / TURNS as f32;
    std::array::from_fn(|i| {
        let a = (i as f32 + turn) * step;
        (a.cos(), a.sin())
    })
}

// How well one of these colours fits.
fn like(all: &[Seen], own: Tone) -> f32 {
    const WIDE: f32 = 0.05;
    let near = |s: &Seen| {
        let d = less(own, s.tone);
        (-dot(d, d) / (2.0 * WIDE * WIDE)).exp()
    };
    all.iter().map(near).fold(0.0, f32::max)
}

// How different the colours of one side are among each other.
fn mixed(all: &[Seen]) -> f32 {
    let far = |s: &Seen| {
        let d = less(s.tone, all[0].tone);
        dot(d, d).sqrt()
    };
    all.iter().map(far).sum::<f32>() / all.len() as f32
}

// How much of a point belongs to the object, from the colours on both sides of the edge near it: the pair that
// explains the point best. `said` is what the mask says there.
fn share(own: Tone, inside: &[Seen], outside: &[Seen], said: f32) -> f32 {
    let nearest = |all: &[Seen]| all.iter().map(|s| s.far).fold(f32::MAX, f32::min);
    let (near_in, near_out) = (nearest(inside), nearest(outside));
    let (mut best, mut part, mut off, mut wide) = (f32::MAX, said, 0.0, 0.0);
    for i in inside {
        for o in outside {
            let (span, from) = (less(i.tone, o.tone), less(own, o.tone));
            let all = dot(span, span);
            let a = (dot(from, span) / all.max(1e-5)).clamp(0.0, 1.0);
            let rest = less(from, span.map(|v| v * a));
            let rest = dot(rest, rest).sqrt();
            let way = i.far / near_in + o.far / near_out;
            let price =
                rest * 30.0 + way * 0.12 + (a - said).abs() * 0.8 + 0.02 / (all + 1e-4).sqrt();
            if price < best {
                (best, part, off, wide) = (price, a, rest, all.sqrt());
            }
        }
    }
    // A colour that both sides have says nothing: then the mask is right.
    let both = like(inside, own).min(like(outside, own));
    let told = |v: f32| v + (said - v) * smooth(0.01, 0.2, both);
    let sure = (-off * off / 0.005).exp() * smooth(0.04, 0.16, wide);
    if sure > 0.99 {
        return told(part);
    }
    // No pair explains it. A colour that is on neither side belongs to the one with the more different colours.
    let (is_in, is_out) = (like(inside, own) * said, like(outside, own) * (1.0 - said));
    let new_in = said * (mixed(inside) * 0.7 + 0.01);
    let new_out = (1.0 - said) * (mixed(outside) + 0.06);
    let few = 0.075 / (new_in + new_out + 1e-6);
    let by_look = (is_in + few * new_in) / (is_in + is_out + few * (new_in + new_out) + 1e-6);
    told(part * sure + by_look * (1.0 - sure))
}

// Works out every open point of a picture. `known` says where colours of either side can be taken from, and
// `far` how many points away they are looked for.
pub fn worked_out(
    pic: &[Plane; 3],
    calm: &[Plane; 3],
    open: &[Side],
    known: &[Side],
    said: &[f32],
    w: usize,
    far: usize,
) -> Vec<f32> {
    let h = open.len() / w;
    let tone = |of: &[Plane; 3], i: usize| [of[0][i], of[1][i], of[2][i]];
    let one = |x: usize, y: usize| {
        let (mut inside, mut outside) = ([Seen::default(); WAYS], [Seen::default(); WAYS]);
        let (mut many_in, mut many_out) = (0, 0);
        for (dx, dy) in ways(x, y) {
            let (mut found_in, mut found_out) = (false, false);
            for s in 1..=far {
                let at = |v: usize, d: f32| (v as f32 + d * s as f32).round();
                let (px, py) = (at(x, dx), at(y, dy));
                if px < 0.0 || py < 0.0 || px >= w as f32 || py >= h as f32 {
                    break;
                }
                let i = py as usize * w + px as usize;
                let (list, many, found) = match known[i] {
                    Side::In => (&mut inside, &mut many_in, &mut found_in),
                    Side::Out => (&mut outside, &mut many_out, &mut found_out),
                    Side::Open => continue,
                };
                if !*found {
                    let tone = tone(calm, i);
                    list[*many] = Seen {
                        tone,
                        far: s as f32,
                    };
                    (*many, *found) = (*many + 1, true);
                }
                if found_in && found_out {
                    break;
                }
            }
        }
        let i = y * w + x;
        match many_in == 0 || many_out == 0 {
            true => said[i],
            false => share(
                tone(pic, i),
                &inside[..many_in],
                &outside[..many_out],
                said[i],
            ),
        }
    };
    let mut out = vec![0.0; open.len()];
    out.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        for (x, o) in row.iter_mut().enumerate() {
            *o = match open[y * w + x] {
                Side::Out => 0.0,
                Side::In => 1.0,
                Side::Open => one(x, y),
            };
        }
    });
    out
}
