use super::eval::rand;
use super::fun::{Fun, MOST};

// The width of an edge when a formula says nothing about it. A shader knows how large a pixel is.
const FINE: f32 = 0.001;

// Signs of a machine font from empty to full: `.:-/+x=o%#@`, five dots wide and seven high.
// INVARIANT: the same numbers as `f_signs` in `help.wgsl`.
const SIGNS: [[u32; 2]; 12] = [
    [0, 0],
    [0, 128],
    [128, 128],
    [458752, 0],
    [139792, 1058],
    [1020032, 132],
    [141856, 554],
    [31744, 31],
    [574912, 465],
    [139891, 26402],
    [359754, 10591],
    [718382, 30781],
];

// The digits and the letters of the same font.
// INVARIANT: the same numbers as `f_chars` in `help.wgsl`.
const CHARS: [[u32; 2]; 36] = [
    [714286, 14899],
    [135364, 14468],
    [410158, 31778],
    [475663, 15888],
    [305544, 8479],
    [539711, 14896],
    [492620, 14897],
    [139807, 2114],
    [476718, 14897],
    [1001006, 6416],
    [1033774, 17969],
    [509487, 15921],
    [34350, 14881],
    [575023, 15921],
    [492607, 31777],
    [492607, 1057],
    [951854, 31281],
    [1033777, 17969],
    [135310, 14468],
    [270620, 6440],
    [103729, 17701],
    [33825, 31777],
    [710513, 17969],
    [841329, 17969],
    [575022, 14897],
    [509487, 1057],
    [575022, 22837],
    [509487, 17701],
    [459838, 15888],
    [135327, 4228],
    [575025, 14897],
    [575025, 4433],
    [706097, 18293],
    [141873, 17962],
    [141873, 4228],
    [139807, 31778],
];

fn out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    (1.0 - (-10.0 * x).exp2()) / (1.0 - (-10.0f32).exp2())
}

fn snap(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x < 0.5 {
        16.0 * x.powi(5)
    } else {
        1.0 - (2.0 - 2.0 * x).powi(5) / 2.0
    }
}

fn boxed([x, y, w, h, r, ..]: [f32; MOST]) -> f32 {
    let (qx, qy) = (x.abs() - w + r, y.abs() - h + r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn seg([x, y, ax, ay, bx, by, ..]: [f32; MOST]) -> f32 {
    let (px, py, dx, dy) = (x - ax, y - ay, bx - ax, by - ay);
    let k = ((px * dx + py * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (px - dx * k).hypot(py - dy * k)
}

fn dither(x: f32, y: f32) -> f32 {
    let two = |x: f32, y: f32| {
        let (x, y) = (x.floor(), y.floor());
        let v = x / 2.0 + y * y * 0.75;
        v - v.floor()
    };
    let (x, y) = (x.floor(), y.floor());
    (two(x / 4.0, y / 4.0) / 4.0 + two(x / 2.0, y / 2.0)) / 4.0 + two(x, y) + 1.0 / 128.0
}

// How far the middle of the nearest cell is, and which one it is.
fn cells(x: f32, y: f32) -> [f32; 2] {
    let (i, j) = (x.floor(), y.floor());
    let mut best = [9.0, 0.0];
    for dy in [-1.0, 0.0, 1.0] {
        for dx in [-1.0, 0.0, 1.0] {
            let (cx, cy) = (i + dx, j + dy);
            let at = [cx + rand(cx, cy), cy + rand(cx + 37.0, cy + 11.0)];
            let far = (at[0] - x).hypot(at[1] - y);
            if far < best[0] {
                best = [far, rand(cx + 5.0, cy + 71.0)];
            }
        }
    }
    best
}

fn glyph(n: f32, u: f32, v: f32) -> f32 {
    dots(SIGNS[(n.clamp(0.0, 1.0) * 11.99) as usize], u, v)
}

fn char_at(n: f32, u: f32, v: f32) -> f32 {
    let n = (n + 0.5).floor();
    dots(CHARS[(n - 36.0 * (n / 36.0).floor()) as usize], u, v)
}

// Whether there is a dot of a sign at this place in it. The last column and the last row are the gap to the next.
fn dots(which: [u32; 2], u: f32, v: f32) -> f32 {
    let (col, row) = ((u * 6.0).floor(), (v * 8.0).floor());
    if !(0.0..5.0).contains(&col) || !(0.0..7.0).contains(&row) {
        return 0.0;
    }
    let (col, row) = (col as u32, row as u32);
    let bits = if row < 4 { which[0] } else { which[1] };
    (bits >> ((row % 4) * 5 + col) & 1) as f32
}

fn one_of(v: &[f32]) -> f32 {
    let n = (v.len() - 1) as f32;
    let i = (v[0] + 0.5).floor();
    v[1 + (i - n * (i / n).floor()) as usize]
}

// INVARIANT: every step below only swaps the numbers below `1 << bits`, so each place is taken once. A number
// that lands behind the last place is swapped again until it does not.
fn shuffled(i: f32, n: f32) -> f32 {
    let n = (n + 0.5).floor().clamp(1.0, 65536.0) as u32;
    let i = (i + 0.5).floor();
    let mut x = (i - n as f32 * (i / n as f32).floor()) as u32 % n;
    let bits = (32 - (n - 1).leading_zeros()).max(1);
    let (all, half) = ((1u32 << bits) - 1, bits.div_ceil(2));
    for _ in 0..64 {
        for k in [2654435769u32, 1597334677, 3812015801] {
            x = (x.wrapping_mul(k).wrapping_add(k >> 7)) & all;
            x ^= x >> half;
        }
        if x < n {
            break;
        }
    }
    x as f32 / (n - 1).max(1) as f32
}

// Nothing for a function that is not one of these.
pub fn more(f: Fun, v: [f32; MOST], many: usize) -> Option<f32> {
    let [a, b, c, ..] = v;
    Some(match f {
        Fun::Out => out(a),
        Fun::Into => 1.0 - out(1.0 - a),
        Fun::Snap => snap(a),
        Fun::RotX => a * c.cos() - b * c.sin(),
        Fun::RotY => a * c.sin() + b * c.cos(),
        Fun::Box => boxed(v),
        Fun::Seg => seg(v),
        Fun::Fill => (0.5 - a / if many < 2 { FINE } else { b.abs().max(FINE) }).clamp(0.0, 1.0),
        Fun::Dither => dither(a, b),
        Fun::Cells => cells(a, b)[0],
        Fun::Cell => cells(a, b)[1],
        Fun::Glyph => glyph(a, b, c),
        Fun::OneOf => one_of(&v[..many]),
        Fun::Shuffled => shuffled(a, b),
        Fun::CharAt => char_at(a, b, c),
        _ => return None,
    })
}
