use crate::sound::dsp::curve::{edges, smooth};
use crate::sound::dsp::filter::Filter;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::{hz, sine};
use crate::sound::effects::kit::{in_room, Make};
use crate::sound::SR;

// A tape that somebody holds: what was playing sinks and slows down until it stands.
pub fn tape_stop(m: &Make) -> Stereo {
    let mut c = m.chance("tape");
    let n = m.len();
    let mut out = Stereo::silent(n);
    let chord = [
        [57.0, 64.0, 69.0, 72.0],
        [55.0, 62.0, 67.0, 71.0],
        [53.0, 60.0, 65.0, 69.0],
    ][m.take as usize % 3];
    let turn = |t: f32| (1.0 - t / 0.93).max(0.0).powf(0.8);
    let mut at = 0.0f32;
    let mut f = [Filter::low(4_000.0), Filter::low(4_000.0)];
    let off: Vec<f32> = chord.iter().map(|_| c.within(0.0, 1.0)).collect();
    for i in 0..n {
        let t = i as f32 / n as f32;
        let speed = turn(t);
        at += speed / SR;
        if i % 16 == 0 {
            let open = crate::sound::dsp::filter::Shape::Low {
                hz: 180.0 + 5_200.0 * speed,
                q: 0.8,
            };
            f[0].turn(open);
            f[1].turn(open);
        }
        let beat = 0.6 + 0.4 * (-((at * 4.0).fract()) * 3.0).exp();
        let (mut l, mut r) = (0.0, 0.0);
        for (k, note) in chord.iter().enumerate() {
            let w = at * hz(note + m.pitch) + off[k];
            let v = sine(w) + 0.45 * sine(w * 2.0) + 0.22 * sine(w * 3.0) + 0.1 * sine(w * 5.0);
            let side = if k % 2 == 0 { 0.62 } else { 0.38 };
            l += v * side;
            r += v * (1.0 - side);
        }
        let hiss = c.both() * 0.05;
        let loud = beat * smooth(speed * 3.0) * smooth(t * m.secs / 0.01);
        out.l[i] = f[0].run(l * 0.3 + hiss) * loud;
        out.r[i] = f[1].run(r * 0.3 + hiss) * loud;
    }
    in_room(&mut out, 0.5, 0.12);
    out
}

// A picture that breaks up: short pieces of coarse tones that jump, stick and repeat.
pub fn glitch(m: &Make) -> Stereo {
    let mut c = m.chance("glitch");
    let mut out = Stereo::silent(m.len());
    let mut at = 0.0;
    while at < m.secs - 0.03 {
        let long = [0.018, 0.03, 0.045, 0.06][c.below(4)];
        let again = [1, 1, 2, 3, 4][c.below(5)];
        let pitch = 190.0 * 2f32.powf(c.below(16) as f32 / 3.0) * m.up();
        let coarse = [6, 9, 14, 22][c.below(4)];
        let noisy = c.often(0.35);
        let mut x = Vec::with_capacity((long * SR) as usize);
        let (mut turns, mut held) = (0.0f32, 0.0f32);
        for i in 0..(long * SR) as usize {
            if i % coarse == 0 {
                let v = if noisy {
                    c.both()
                } else {
                    sine(turns).signum() * 0.5 + 0.5 * sine(turns * 1.5)
                };
                held = (v * 6.0).round() / 6.0;
            }
            turns += pitch / SR;
            x.push(held);
        }
        edges(&mut x, 0.0008, 0.002);
        let (pan, loud) = (c.within(-0.7, 0.7), c.within(0.4, 1.0));
        for _ in 0..again {
            out.add_mono(&x, (at * SR) as usize, loud, pan);
            at += long;
        }
        if c.often(0.45) {
            at += c.within(0.015, 0.07) * (1.6 - m.strength);
        }
    }
    let mut low = [Filter::low(7_200.0), Filter::low(7_200.0)];
    for i in 0..out.len() {
        out.l[i] = low[0].run(out.l[i]);
        out.r[i] = low[1].run(out.r[i]);
    }
    in_room(&mut out, 0.3, 0.1);
    out
}
