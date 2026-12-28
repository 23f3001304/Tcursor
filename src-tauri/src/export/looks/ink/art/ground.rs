use crate::export::looks::ink::pen::paint::{light, Paint, Rgb};
use crate::export::looks::ink::pen::turn::STILL;
use crate::export::looks::ink::pen::{Edge, Pen};

// Where the lamp hangs, how wide its field is and how soft its edge, as parts of the page.
const LAMP: [f32; 2] = [0.2, -0.1];
const FIELD: [f32; 2] = [0.95, 1.05];
const SOFT: f32 = 0.24;
// The light wanders by this part of the page, once around in so many seconds.
const DRIFT: f32 = 0.035;
const ROUND: f32 = 19.0;

// The same colour under a lamp and away from it. A dark ground gets lighter in its own hue and a light one
// darker in it, so that neither turns grey.
fn lit(tone: Rgb) -> (Rgb, Rgb) {
    let most = tone.iter().copied().fold(0.02, f32::max);
    let hue = tone.map(|v| (v / most).powf(1.4));
    let bright = light(tone);
    let up = [0, 1, 2].map(|k| {
        let dark = tone[k] + hue[k] * 0.15 * (1.0 - bright);
        let pale = tone[k] + (1.0 - tone[k]) * 0.6;
        dark + (pale - dark) * bright
    });
    let deep = 0.62 + 0.27 * bright;
    let low = [0, 1, 2].map(|k| tone[k] * (deep + (1.0 - deep) * 0.35 * hue[k]));
    (up.map(|v| v.clamp(0.0, 1.0)), low)
}

// A ground over the whole picture, which does not move with the drawing, or in the box `within` that does. `much` is
// how much of it there is and `lamp` how strong the light on it is: 0 is one flat colour.
pub fn ground(pen: &mut Pen, tone: Rgb, much: f32, lamp: f32, t: f32, within: Option<[f32; 4]>) {
    let [w, h] = within.map_or(pen.page.size, |[_, _, w, h]| [w, h]);
    let past = if within.is_some() { 0.0 } else { 2.0 };
    let all = [-past, -past, w + past, h + past];
    let on = |a: Rgb| [0, 1, 2].map(|k| tone[k] + (a[k] - tone[k]) * lamp);
    let (up, low) = lit(tone);
    let (up, low) = (on(up), on(low));
    let half = [0, 1, 2].map(|k| tone[k] + (up[k] - tone[k]) * 0.4);
    pen.apart(|p| {
        match within {
            Some([x, y, ..]) => p.shift(x, y),
            None => p.at = STILL,
        }
        if lamp <= 0.0 {
            return p.fill(all, 0.0, Paint::from(tone).thin(much));
        }
        let run = Paint::four(
            [(half, 1.0), (tone, 1.0), (low, 1.0), (low, 1.0)],
            [0.45, 1.0],
            [w * LAMP[0], h * LAMP[1]],
            [w * 0.86, h * 1.08],
        );
        p.fill(all, 0.0, run.thin(much));
        let a = t / ROUND * std::f32::consts::TAU;
        let mid = [
            w * (LAMP[0] + DRIFT * a.sin()),
            h * (LAMP[1] + DRIFT * a.cos()),
        ];
        let [fw, fh] = [w * FIELD[0], h * FIELD[1]];
        let field = [
            mid[0] - fw / 2.0,
            mid[1] - fh / 2.0,
            mid[0] + fw / 2.0,
            mid[1] + fh / 2.0,
        ];
        let glow = Paint::from(up).thin(0.75 * much * lamp);
        p.boxed(field, fw.min(fh) / 2.0, Edge::soft(h * SOFT), glow);
    });
}

#[cfg(test)]
mod tests {
    use super::lit;
    use crate::export::looks::ink::pen::paint::{hex, light};

    #[test]
    fn light_keeps_the_hue_and_the_words_on_it_can_be_read() {
        for c in [0x0b0d11, 0xefede8, 0x0b2039, 0xf0512f, 0x000000, 0xffffff] {
            let tone = hex(c);
            let (up, low) = lit(tone);
            assert!(light(up) >= light(tone) - 1e-4 && light(low) <= light(tone));
            let far = light(up) - light(low);
            assert!(far < 0.27, "{c:06x}: {far}");
        }
        let (up, _) = lit(hex(0x0b2039));
        assert!(up[2] > up[1] && up[1] > up[0]);
    }
}
