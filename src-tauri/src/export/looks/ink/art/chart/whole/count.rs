use super::super::kit::{Label, Sheet};
use super::{halves, list, shares};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::art::draw::mark;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

const SIDE: usize = 10;
const MOST: usize = 100;

// How many of `all` fields every part gets. INVARIANT: together they are as many as the parts are of the
// whole, whatever is lost by rounding each one.
fn fields(shares: &[f32], all: usize) -> Vec<usize> {
    let want: Vec<f32> = shares.iter().map(|s| s * all as f32).collect();
    let mut out: Vec<usize> = want.iter().map(|v| v.floor() as usize).collect();
    let sum = (want.iter().sum::<f32>().round() as usize).min(all);
    let mut order: Vec<usize> = (0..want.len()).collect();
    order.sort_by(|a, b| (want[*b].fract()).total_cmp(&want[*a].fract()));
    for i in order
        .into_iter()
        .cycle()
        .take(sum.saturating_sub(out.iter().sum()))
    {
        out[i] += 1;
    }
    out
}

// A hundred fields, one for each percent.
pub fn waffle(pen: &mut Pen, s: &Sheet) {
    let ([x, y, side, _], beside) = halves(s);
    let each = side / SIDE as f32;
    let (gap, count) = (each * 0.12, SIDE * SIDE);
    let parts = fields(&shares(s), count);
    let whose = |i: usize| {
        let mut to = 0;
        parts.iter().position(|n| {
            to += n;
            i < to
        })
    };
    for i in 0..count {
        // It fills from its lower left corner.
        let (row, column) = (SIDE - 1 - i / SIDE, i % SIDE);
        let at = [x + each * column as f32, y + each * row as f32];
        let own = [
            at[0] + gap / 2.0,
            at[1] + gap / 2.0,
            at[0] + each - gap / 2.0,
            at[1] + each - gap / 2.0,
        ];
        let q = s.grown(i, count);
        pen.fill(
            own,
            each * 0.16,
            Paint::from(s.hair).thin((s.l.grown * 5.0).min(1.0)),
        );
        if let Some(p) = whose(i) {
            pen.fill(own, each * 0.16, Paint::from(s.own(p)).thin(q));
        }
    }
    if let Some(on) = beside {
        list(pen, s, on);
    }
}

// So many out of so many, as people or any other icon.
pub fn people(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let row = s.rows[0];
    let count = (s.plot.most.unwrap_or(10.0).round() as usize).clamp(1, MOST);
    let many = (row.value.round().max(0.0) as usize).min(count);
    let icon = if row.icon.is_empty() {
        "user-filled"
    } else {
        &row.icon
    };
    let named = s.plot.names && !row.name.is_empty();
    let room = (h - if named { s.size * 2.2 } else { 0.0 }).max(1.0);
    // The number of columns that makes them largest.
    let size = |c: usize| (w / c as f32).min(room / count.div_ceil(c) as f32);
    let columns = (1..=count)
        .max_by(|a, b| size(*a).total_cmp(&size(*b)).then(b.cmp(a)))
        .unwrap_or(1);
    let each = size(columns);
    let rows = count.div_ceil(columns);
    let (left, top) = (
        x + (w - each * columns as f32) / 2.0,
        y + (room - each * rows as f32) / 2.0,
    );
    for i in 0..count {
        let q = s.grown(i, count);
        let (r, c) = (i / columns, i % columns);
        let own = each * 0.86 * (0.8 + 0.2 * q);
        let at = [
            left + each * (c as f32 + 0.5) - own / 2.0,
            top + each * (r as f32 + 0.5) - own / 2.0,
            own,
            own,
        ];
        let tone = if i < many {
            s.tone(row)
        } else {
            s.l.ink("rest")
        };
        mark(
            pen,
            icon,
            at,
            own / 12.0,
            1.0,
            Paint::from(tone).thin((q * 2.0).min(1.0)),
        );
    }
    if named {
        let own = Label {
            alpha: (s.l.grown * 3.0).min(1.0),
            wide: Some(w),
            ..s.label(&row.name, [x + w / 2.0, y + h - s.size * 0.9], Side::Middle)
        };
        s.put(pen, own);
    }
}
