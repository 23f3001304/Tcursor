use super::super::kit::{above, rungs, step, Label, Sheet, GAP, SMALL};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

const NAMED: usize = 14;

fn ends(all: impl Iterator<Item = f32> + Clone) -> [f32; 3] {
    let hi = all.clone().fold(f32::MIN, f32::max);
    let lo = all.fold(f32::MAX, f32::min);
    let lo = if lo < (hi - lo) * 1.2 {
        lo.min(0.0)
    } else {
        lo
    };
    let by = step(above(lo, hi) - lo, 4.0);
    let lo = (lo / by).floor() * by;
    [lo, ((hi / by).ceil() * by).max(lo + by), by]
}

// How two numbers go together: the first across, the second up, and the third is how large the dot is.
pub fn dots(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let size = s.size * SMALL;
    let [lx, hx, bx] = ends(s.rows.iter().map(|r| r.at(0)));
    let [ly, hy, by] = ends(s.rows.iter().map(|r| r.at(1)));
    // What the plot says about its scale is about the one that goes up.
    let ly = s.plot.least.unwrap_or(ly);
    let hy = above(ly, s.plot.most.unwrap_or(hy));
    let by = match (s.plot.least, s.plot.most) {
        (None, None) => by,
        _ => step(hy - ly, 4.0),
    };
    let titles = |i: usize| {
        s.plot
            .columns
            .get(i)
            .map(String::as_str)
            .unwrap_or_default()
    };
    let left = s.wide(&s.say(hy), size).max(s.wide(&s.say(ly), size)) + size;
    let head = if titles(1).is_empty() {
        size
    } else {
        size * 2.0
    };
    let foot = size * if titles(0).is_empty() { 1.8 } else { 3.0 };
    let (from, top) = (x + left, y + head);
    let (wide, high) = ((w - left - size * 2.0).max(1.0), (h - head - foot).max(1.0));
    let on = |a: f32, b: f32| {
        [
            from + wide * (a - lx) / (hx - lx),
            top + high * (1.0 - (b - ly) / (hy - ly)),
        ]
    };
    for v in rungs(ly, hy, by) {
        let at = on(lx, v);
        if s.plot.grid {
            s.hairline(pen, at, [from + wide, at[1]]);
        }
        s.put(
            pen,
            s.small(s.rung(v, by), [from - size * 0.6, at[1]], Side::Right),
        );
    }
    s.ground(pen, on(lx, ly), on(hx, ly));
    for v in rungs(lx, hx, bx) {
        let at = on(v, ly);
        s.hairline(pen, at, [at[0], at[1] + size * 0.35]);
        s.put(
            pen,
            s.small(
                s.rung(v, bx),
                [on(v, ly)[0], top + high + size],
                Side::Middle,
            ),
        );
    }
    s.put(pen, s.small(titles(1), [x, y + size * 0.6], Side::Left));
    s.put(
        pen,
        s.small(titles(0), [from + wide, y + h - size * 0.6], Side::Right),
    );
    let far = s.rows.iter().map(|r| r.at(2)).fold(0.0, f32::max);
    let big = (w.min(h) * 0.09).max(8.0);
    let radius = |v: f32| match far > 0.0 {
        true => (v.max(0.0) / far).sqrt() * big,
        false => (s.size * 0.32).max(6.0),
    };
    // Large ones first, so that no small one is hidden, and those it is about last.
    let mut order: Vec<usize> = (0..s.rows.len()).collect();
    order.sort_by(|a, b| {
        let of = |i: usize| (s.is_focus(s.rows[i]), -radius(s.rows[i].at(2)));
        of(*a).0.cmp(&of(*b).0).then(of(*a).1.total_cmp(&of(*b).1))
    });
    for (nth, i) in order.iter().enumerate() {
        let r = s.rows[*i];
        let q = s.grown(nth, s.rows.len());
        let (at, own) = (on(r.at(0), r.at(1)), radius(r.at(2)) * q);
        pen.dot(at, own + GAP * 0.7, Paint::from(s.l.ink("card")).thin(0.8));
        pen.dot(at, own, Paint::from(s.tone(r)).thin(0.92));
    }
    // Names lie over all dots: inside of a dot that has room for its own, else beside it.
    for (nth, i) in order.into_iter().enumerate() {
        let (r, q) = (s.rows[i], s.grown(nth, s.rows.len()));
        let (at, own) = (on(r.at(0), r.at(1)), radius(r.at(2)) * q);
        let named = if s.focused() {
            s.is_focus(r)
        } else {
            s.rows.len() <= NAMED
        };
        if s.plot.names && named && !r.name.is_empty() {
            let long = s.wide(&r.name, size * 1.15);
            let after = at[0] + own + size * 0.5;
            let (at, side) = match () {
                _ if long + size * 0.6 < own * 2.0 => (at, Side::Middle),
                _ if after + long < x + w => ([after, at[1]], Side::Left),
                _ => ([at[0] - own - size * 0.5, at[1]], Side::Right),
            };
            let tone = match side {
                Side::Middle => s.upon(s.tone(r)),
                _ => s.ink,
            };
            let own = Label {
                size: size * 1.15,
                tone,
                alpha: ((q - 0.5) * 2.0).clamp(0.0, 1.0),
                ..s.label(&r.name, at, side)
            };
            s.put(pen, own);
        }
    }
}
