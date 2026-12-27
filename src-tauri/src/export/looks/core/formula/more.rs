use super::eval::rand;
use super::fun::Fun;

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

fn boxed([x, y, w, h, r, _]: [f32; 6]) -> f32 {
    let (qx, qy) = (x.abs() - w + r, y.abs() - h + r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn seg([x, y, ax, ay, bx, by]: [f32; 6]) -> f32 {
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
    let which = SIGNS[(n.clamp(0.0, 1.0) * 11.99) as usize];
    let (col, row) = ((u * 6.0).floor(), (v * 8.0).floor());
    if !(0.0..5.0).contains(&col) || !(0.0..7.0).contains(&row) {
        return 0.0;
    }
    let (col, row) = (col as u32, row as u32);
    let bits = if row < 4 { which[0] } else { which[1] };
    (bits >> ((row % 4) * 5 + col) & 1) as f32
}

pub fn more(f: Fun, v: [f32; 6], many: usize) -> f32 {
    let [a, b, c, ..] = v;
    match f {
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
        // Nobody can see the picture from here.
        _ => 0.5,
    }
}
