use super::fun::{Fun, MOST};
use crate::edit::art::ready::land::land;
use crate::edit::art::row::Row;
use crate::edit::words::motion::Ease;
use crate::export::looks::ink::free::act::ease::ease;

// What a drawing knows besides the names in its formulas: the rows of its table and the size of its sheet.
#[derive(Clone, Copy, Default)]
pub struct Table<'a> {
    pub rows: &'a [Row],
    pub size: [f32; 2],
}

// Nearer than this to a whole number is meant as that number.
const NEAR: f32 = 1e-4;

pub fn columns(rows: &[Row]) -> usize {
    rows.iter().map(Row::columns).max().unwrap_or(0)
}

fn every(rows: &[Row], pick: fn(f32, f32) -> f32) -> f32 {
    let all = rows.iter().flat_map(|r| (0..r.columns()).map(|c| r.at(c)));
    all.reduce(pick).unwrap_or(0.0)
}

// The two whole numbers around `v` within `n` of them, and how far it is from the first to the second one.
fn around(v: f32, n: usize) -> (usize, usize, f32) {
    let v = v.clamp(0.0, n.saturating_sub(1) as f32);
    let near = v.round();
    let v = if (v - near).abs() < NEAR { near } else { v };
    let (a, b) = (v.floor(), v.ceil());
    (a as usize, b as usize, v - a)
}

// The way through four values from the second one to the third. INVARIANT: its slope is 0 where the values turn, so it
// never goes beyond them (Fritsch and Carlson).
fn curve([a, b, c, d]: [f32; 4], [first, last]: [bool; 2], t: f32) -> f32 {
    let (into, on, out) = (b - a, c - b, d - c);
    let slope = |p: f32, q: f32| match p * q > 0.0 {
        true => p.signum() * p.abs().min(q.abs()).min((p + q).abs() / 4.0) * 2.0,
        false => 0.0,
    };
    let (mut p, mut q) = (slope(into, on), slope(on, out));
    if first {
        p = (3.0 * on - q) / 2.0;
    }
    if last {
        q = (3.0 * on - p) / 2.0;
    }
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * b
        + (t3 - 2.0 * t2 + t) * p
        + (3.0 * t2 - 2.0 * t3) * c
        + (t3 - t2) * q
}

// The value at a row and a column. `soft` leads in a curve from one to the next.
fn value(rows: &[Row], row: f32, col: f32, soft: bool) -> f32 {
    let wide = columns(rows);
    if rows.is_empty() || wide == 0 {
        return 0.0;
    }
    let ((r, s, down), (c, _, right)) = (around(row, rows.len()), around(col, wide));
    let along = |t: f32, i: usize, n: usize, at: &dyn Fn(usize) -> f32| match (t, soft) {
        (t, _) if t <= 0.0 => at(i),
        (t, false) => at(i) + (at(i + 1) - at(i)) * t,
        (t, true) => {
            let four = [i.saturating_sub(1), i, i + 1, (i + 2).min(n - 1)];
            curve(four.map(at), [i == 0, i + 2 >= n], t)
        }
    };
    let across = |r: usize| along(right, c, wide, &|c| rows[r].at(c));
    match (right > 0.0, down > 0.0) {
        (_, false) => across(r),
        (false, true) => along(down, r, rows.len(), &|r| rows[r].at(c)),
        (true, true) => across(r) + (across(s) - across(r)) * down,
    }
}

fn column(rows: &[Row], col: f32) -> impl Iterator<Item = f32> + Clone + '_ {
    let col = col.round().max(0.0) as usize;
    rows.iter().map(move |r| r.at(col))
}

fn upto(rows: &[Row], row: f32, col: f32) -> f32 {
    let row = row.clamp(0.0, rows.len() as f32);
    let whole = (row + NEAR).floor();
    let part = (row - whole).max(0.0);
    let mut all = column(rows, col);
    let before: f32 = all.by_ref().take(whole as usize).sum();
    before + all.next().map_or(0.0, |v| v * part)
}

// The values that come before the one of this row when the largest is first. Equal ones keep their order.
fn larger(rows: &[Row], row: f32, col: f32) -> impl Iterator<Item = f32> + '_ {
    let nth = (row.round().max(0.0) as usize).min(rows.len().saturating_sub(1));
    let own = column(rows, col).nth(nth).unwrap_or(0.0);
    let all = column(rows, col).enumerate();
    all.filter(move |(i, v)| *v > own || (*v == own && *i < nth))
        .map(|(_, v)| v)
}

fn row_at(rows: &[Row], amount: f32, col: f32) -> f32 {
    let mut end = 0.0;
    let past = |v: f32| {
        end += v.max(0.0);
        end > amount + NEAR
    };
    let all = column(rows, col).map(past);
    let last = rows.len().saturating_sub(1);
    all.enumerate().find(|r| r.1).map_or(last, |r| r.0) as f32
}

fn late(all: f32, place: f32, spread: f32) -> f32 {
    let spread = spread.max(0.0);
    let own = all * (1.0 + spread) - place.clamp(0.0, 1.0) * spread;
    ease(Ease::Smooth, own.clamp(0.0, 1.0))
}

// What only a formula of a drawing can ask for. Without a column it is the first one.
pub fn told(f: Fun, [a, b, c, ..]: [f32; MOST], many: usize, table: &Table) -> f32 {
    let rows = table.rows;
    match f {
        Fun::Val => value(rows, a, b, false),
        Fun::Flow => value(rows, a, b, true),
        Fun::Upto => upto(rows, a, b),
        Fun::Rank => larger(rows, a, b).count() as f32,
        Fun::Ahead => larger(rows, a, b).sum(),
        Fun::RowAt => row_at(rows, a, b),
        Fun::Top => column(rows, a).reduce(f32::max).unwrap_or(0.0),
        Fun::Low => column(rows, a).reduce(f32::min).unwrap_or(0.0),
        Fun::Rows => rows.len() as f32,
        Fun::Cols => columns(rows) as f32,
        Fun::Highest => every(rows, f32::max),
        Fun::Lowest => every(rows, f32::min),
        Fun::Wide => table.size[0],
        Fun::High => table.size[1],
        Fun::Late => late(a, b, if many < 3 { 1.0 } else { c }),
        Fun::Land => land(a, b) as u8 as f32,
        // Nobody can see the picture from here.
        _ => 0.5,
    }
}
