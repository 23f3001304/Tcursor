use super::super::kit::{Label, Sheet};
use super::super::scale::apart;
use super::labels::{high, label, wide_of};
use super::shares;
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

// A hundred fields, one for each percent. Beside them, at the height of its own fields, stands what each part is.
pub fn waffle(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let named = s.plot.names && s.rows.iter().any(|r| !r.name.is_empty());
    let air = s.size * 1.6;
    let longest = (0..s.rows.len()).map(|i| wide_of(s, i)).fold(0.0, f32::max);
    let room = if named {
        longest.min(w * 0.45) + air
    } else {
        0.0
    };
    let side = (w - room).min(h).max(1.0);
    let (x, y) = (x + (w - side - room) / 2.0, y + (h - side) / 2.0);
    let each = side / SIDE as f32;
    let (gap, count) = (each * 0.09, SIDE * SIDE);
    let parts = fields(&shares(s), count);
    let mut from = 0;
    let mut middles = Vec::with_capacity(parts.len());
    for (p, n) in parts.iter().enumerate() {
        middles.push(y + side - (from as f32 + *n as f32 / 2.0) / count as f32 * side);
        for i in from..from + n {
            let q = s.grown(i, count);
            pen.fill(
                field([x, y], each, gap, i),
                0.0,
                Paint::from(s.own(p)).thin(q),
            );
        }
        from += n;
    }
    for i in from..count {
        let c = Paint::from(s.hair).thin((s.l.grown * 5.0).min(1.0));
        pen.fill(field([x, y], each, gap, i), 0.0, c);
    }
    if named {
        let half = high(s) / 2.0;
        apart(&mut middles, high(s) * 1.1, y + half, y + side - half);
        for (i, at) in middles.into_iter().enumerate() {
            label(
                pen,
                s,
                i,
                [x + side + air, at],
                Side::Left,
                room - air + 1.0,
            );
        }
    }
}

// Where the field `i` lies. They fill from the lower left corner.
fn field([x, y]: [f32; 2], each: f32, gap: f32, i: usize) -> [f32; 4] {
    let (row, column) = (SIDE - 1 - i / SIDE, i % SIDE);
    let at = [x + each * column as f32, y + each * row as f32];
    [
        at[0] + gap / 2.0,
        at[1] + gap / 2.0,
        at[0] + each - gap / 2.0,
        at[1] + each - gap / 2.0,
    ]
}

// So many out of so many, each a dot, or an icon if the row names one.
pub fn people(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let row = s.rows[0];
    let count = (s.plot.most.unwrap_or(10.0).round() as usize).clamp(1, MOST);
    let many = (row.value.round().max(0.0) as usize).min(count);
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
        let paint = Paint::from(tone).thin((q * 2.0).min(1.0));
        match row.icon.is_empty() {
            true => pen.dot([at[0] + own / 2.0, at[1] + own / 2.0], own * 0.46, paint),
            false => mark(pen, &row.icon, at, own / 12.0, 1.0, paint),
        }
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
