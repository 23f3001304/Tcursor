use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::{from_right, inside, up, QUIET};
use crate::export::looks::ink::kit::{plain, said, BODY};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::shape::signs::clusters;
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{on, Paint, Rgb, INK, NIGHT, PAPER};
use crate::export::looks::ink::pen::shapes::sized;
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::Pen;

const NAME: Style = plain(720, -0.015, 1.12);

struct Plate<'a> {
    now: &'a Now<'a>,
    k: f32,
    // The edge of the page that it stands at, and its foot.
    edge: f32,
    foot: f32,
    right: bool,
    tone: Rgb,
}

impl Plate<'_> {
    fn e(&self, d: f32) -> f32 {
        let c = &self.now.c;
        c.smooth(0.35 + d, 1.05 + d) * (1.0 - c.smooth(4.3 - d * 0.5, 4.9 - d * 0.5))
    }

    fn x(&self, wide: f32) -> f32 {
        if self.right {
            self.edge - wide
        } else {
            self.edge
        }
    }

    fn set(&self, pen: &mut Pen, key: &str, s: Style, size: f32, beside: f32) -> Block {
        let room = Room {
            wide: (pen.page.inner() - beside).min(1240.0),
            high: 340.0,
            rows: 2,
        };
        pen.set(said(self.now, key), s, size * self.k, room, Align::Left)
    }
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let ([w, h], right) = (pen.page.size, n.o.is("side", "right"));
    let side = pen.page.side().min(120.0);
    let p = Plate {
        now: n,
        k: 0.75 + 0.42 * n.s,
        edge: if right { w - side } else { side },
        foot: h - if pen.page.wide() { 120.0 } else { h * 0.14 },
        right,
        tone,
    };
    match n.o.pick("look") {
        1 => card(pen, &p),
        2 => bare(pen, &p),
        _ => blocks(pen, &p),
    }
}

// Two bars that slide out of the edge, one after the other.
fn blocks(pen: &mut Pen, p: &Plate) {
    let (k, pad) = (p.k, 72.0 * p.k);
    let name = p.set(pen, "name", NAME, 60.0, pad);
    let role = p.set(pen, "role", BODY, 34.0, pad);
    let mut bar = |b: &Block, air: f32, foot: f32, c: Rgb, d: [f32; 2]| {
        if b.empty() {
            return 0.0;
        }
        let (w, h, e) = (b.wide + pad, b.high + air * k, p.e(d[0]));
        let (x, y) = (p.x(w), foot - h);
        let from = if p.right { x + w * (1.0 - e) } else { x };
        let bar = sized(from, y, w * e, h);
        pen.card(bar, 0.0, c, 0.7 * e);
        let e = p.e(d[1]);
        inside(pen, b, [x + pad / 2.0, y + h / 2.0], on(c), |_| e, bar);
        h
    };
    let high = bar(&role, 21.0, p.foot, PAPER, [0.16, 0.42]);
    bar(&name, 33.0, p.foot - high, p.tone, [0.0, 0.3]);
}

// A white card with the first letters of the name in a circle.
fn card(pen: &mut Pen, p: &Plate) {
    let k = p.k;
    let first = said(p.now, "name").split_whitespace();
    let real = |c: &&str| c.contains(char::is_alphanumeric);
    let first = first.filter_map(|w| clusters(w).into_iter().find(real));
    // What stands between them keeps two Arabic letters from joining.
    let first: Vec<String> = first.take(2).map(str::to_uppercase).collect();
    let first = first.join("\u{200c}");
    let round = if first.is_empty() { 0.0 } else { 120.0 * k };
    let beside = round + 56.0 * k;
    let name = p.set(pen, "name", NAME, 50.4, beside);
    let role = p.set(pen, "role", BODY, 31.3, beside);
    if name.empty() && role.empty() {
        return;
    }
    let gap = if name.empty() || role.empty() {
        0.0
    } else {
        4.0 * k
    };
    let words = name.high + gap + role.high;
    let (w, h) = (
        name.wide.max(role.wide) + beside,
        (words + 52.0 * k).max(round + 32.0 * k),
    );
    let (x, y, e) = (p.x(w), p.foot - h, p.e(0.0));
    pen.alpha = e;
    pen.shift(0.0, (1.0 - e) * 60.0);
    pen.card(sized(x, y, w, h), 24.0 * k, PAPER, 1.0);
    if round > 0.0 {
        let at = [x + 28.0 * k + 48.0 * k, y + h / 2.0];
        pen.dot(at, 48.0 * k, p.tone);
        let room = Room {
            wide: 66.0 * k,
            high: 66.0 * k,
            rows: 1,
        };
        let own = pen.set(&first, NAME, 40.0 * k, room, Align::Middle);
        let e = p.e(0.1);
        up(pen, &own, at, on(p.tone), |_| e);
    }
    let (x, top) = (x + round + 28.0 * k, y + (h - words) / 2.0);
    let (a, b) = (p.e(0.15), p.e(0.25));
    let (wide, back) = (name.wide.max(role.wide), from_right(&[&name, &role]));
    let (xn, xr) = (x + name.inset(wide, back), x + role.inset(wide, back));
    up(pen, &name, [xn, top + name.high / 2.0], INK, |_| a);
    up(
        pen,
        &role,
        [xr, top + words - role.high / 2.0],
        QUIET,
        |_| b,
    );
}

// Only the words, on a picture that gets darker towards the bottom.
fn bare(pen: &mut Pen, p: &Plate) {
    let name = p.set(pen, "name", plain(760, -0.03, 1.1), 66.0, 0.0);
    let role = p.set(pen, "role", BODY, 34.0, 0.0);
    if name.empty() && role.empty() {
        return;
    }
    let ([w, h], e) = (pen.page.size, p.e(0.0));
    let words = name.high + role.high;
    let foot = p.foot + 22.0 * p.k;
    let top = (foot - words - h * 0.14).max(0.0);
    let tone = |a: f32| (NIGHT, a * e);
    let stops = [tone(0.86), tone(0.66), tone(0.3), tone(0.0)];
    let dim = Paint::four(stops, [0.4, 0.72], [0.0, h], [0.0, top]);
    pen.fill([0.0, top, w, h], 0.0, dim);
    let (wide, back) = (name.wide.max(role.wide), from_right(&[&name, &role]));
    let mut words = |b: &Block, y: f32, e: f32| {
        let x = p.x(wide) + b.inset(wide, back);
        let s = Shade::of(PAPER, 0.8 * e * e);
        pen.cast(b, 0..b.spots.len(), x, y + (1.0 - e) * b.size * 0.6, s);
        up(pen, b, [x, y], PAPER, |_| e);
    };
    words(&name, foot - role.high - name.high / 2.0, p.e(0.1));
    words(&role, foot - role.high / 2.0, p.e(0.25));
}
