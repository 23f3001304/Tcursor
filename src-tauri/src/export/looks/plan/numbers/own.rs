use super::rows::{row, ROWS, U};
use crate::export::looks::core::space::{put, Mat};
use crate::export::looks::core::state::Hit;
use crate::export::looks::core::units::Units;
use crate::export::looks::plan::told::Told;

const PTS: usize = 40;
const HITS: usize = 4;
const CARDS: usize = 8;
// A pane of glass is measured on a picture 1080 high whose window is 0.8 of its width.
pub const GLASS: f32 = 938.0;
const MEMBER: usize = 6;
// So many looks fit in one pass.
pub const TOGETHER: usize = PTS / MEMBER;

fn hits(r: &mut [[f32; 4]; ROWS], t: &Told, all: &[Hit], map: &Mat, k: f32, inside: bool) {
    for i in 0..HITS {
        r[row::HITS + i] = match all.get(i).filter(|h| h.age >= 0.0) {
            Some(h) => {
                let [x, y] = if inside { h.at } else { put(map, h.at) };
                [x, y, h.age, k]
            }
            None => [0.0, 0.0, -1.0, 1.0],
        };
    }
    if let Some(g) = t.state.glass {
        let [x, y] = put(map, g.at);
        r[row::HITS] = [x, y, g.on, g.size * GLASS * k];
    }
}

// What one look adds to the numbers of its pass.
pub fn look(r: &mut [[f32; 4]; ROWS], t: &Told, n: &Units, map: &Mat, k: f32, inside: bool) {
    let (s, out, strength) = (&t.state, n.out, t.live.look.strength);
    r[row::SIZE][2] = s.time.unwrap_or(t.live.run);
    r[row::KNOB] = [strength, s.p, s.a, s.b];
    hits(r, t, &t.hits, map, k, inside);
    let q = s.rect;
    r[row::RECT] = match s.on_picture {
        true => [q[0] * out[0], q[1] * out[1], q[2] * out[1], q[3]],
        false => q,
    };
    let depth = match (s.card, s.focus) {
        (Some(_), _) => s.sheen_at,
        (_, Some([x, y])) => (map[2][0] * x as f64 + map[2][1] * y as f64 + map[2][2]) as f32,
        _ => 0.0,
    };
    r[row::RECT2] = [s.corner, s.lift, s.blur * out[1], depth];
    let [a, b, c] = t.o.colour("colour").unwrap_or(s.tint);
    r[row::TINT] = [a, b, c, 1.0];
    let [a, b, c] = t.o.colour("colour2").unwrap_or([1.0; 3]);
    r[row::TINT2] = [a, b, c, 1.0];
    let [alpha, light] = t.seen();
    r[row::CUR][2] = 1.0 - alpha;
    r[row::CUR2][1] = light - 1.0;
    let o = t.o.numbers();
    r[row::OPT] = [o[0], o[1], o[2], o[3]];
    r[row::OPT + 1] = [o[4], o[5], o[6], o[7]];
    let dark = r[row::FLIP][2];
    r[row::FLIP] = [s.flip[0], s.flip[1], dark, t.show()];
    if let Some(last) = s.pts.last() {
        for i in 0..PTS {
            let p = s.pts.get(i).unwrap_or(last);
            let [x, y] = put(map, [p[0], p[1]]);
            let wide = p[2] * k * (0.6 + 0.66 * strength);
            r[row::PTS + i] = match i < s.pts.len() {
                true => [x, y, wide, p[3]],
                false => [x, y, 0.0, 2.0],
            };
        }
    }
    for (i, c) in s.cards.iter().take(CARDS).enumerate() {
        r[row::CARDS + i] = c.rect;
        r[row::LIFTS + i] = [c.up, c.corner, 0.0, 0.0];
    }
}

// Several looks of one key in one pass: each with its box, its spot, its shape, its settings, and its
// colours with its strength. They lie where a drawn line has its points, `parts.wgsl` reads them.
pub fn members(u: &mut U, all: &[U]) {
    let most = all.iter().map(|m| m.0[row::FLIP][3]).fold(0.0, f32::max);
    for (i, m) in all.iter().enumerate().take(TOGETHER) {
        let (r, at) = (&m.0, row::PTS + i * MEMBER);
        let [x, y, _, size] = r[row::HITS];
        let [strength, p, a, b] = r[row::KNOB];
        let [corner, lift, ..] = r[row::RECT2];
        let [red, green, blue, _] = r[row::TINT];
        let [red2, green2, blue2, _] = r[row::TINT2];
        u.0[at] = r[row::RECT];
        let show = if most > 0.0 {
            r[row::FLIP][3] / most
        } else {
            1.0
        };
        u.0[at + 1] = [x, y, show, size];
        u.0[at + 2] = [corner, p, lift, b];
        u.0[at + 3] = r[row::OPT];
        u.0[at + 4] = [red, green, blue, strength];
        u.0[at + 5] = [red2, green2, blue2, a];
    }
    u.0[row::SIZE][3] = all.len().min(TOGETHER) as f32;
    u.0[row::FLIP][3] = most;
}

// Several looks with words of their own stand on one picture: it is blurred and darkened once, by as
// much as the strongest of them asks for, and nobody's words are blurred by somebody else.
pub fn haze(all: &[U]) -> [f32; 2] {
    let most = |f: fn(&U) -> f32| {
        all.iter()
            .map(|u| f(u) * u.0[row::FLIP][3])
            .fold(0.0, f32::max)
    };
    [most(|u| u.0[row::RECT2][2]), most(|u| u.0[row::KNOB][3])]
}

#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
