pub mod chart;
pub mod figure;

use super::beside::{beside, page, place, stand};
use super::parts::{from_right, up, QUIET};
use crate::export::looks::core::space::{clamp01, over, P2};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::{plain, said};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::{Style, Text};
use crate::export::looks::ink::pen::paint::{INK, PAPER};
use crate::export::looks::ink::pen::shapes::sized;
use crate::export::looks::ink::pen::Pen;
use chart::{chart, ease};
use figure::Figure;

const BIG: Style = plain(780, -0.03, 1.1);
const WORDS: Style = plain(520, -0.012, 1.24);
const PAD: f32 = 45.0;
const CHART: f32 = 190.0;

// The card before it is scaled to the page: the picture above the number, or beside it when it is flat.
struct Card {
    size: P2,
    k: f32,
    flat: bool,
    column: f32,
    number: Block,
    label: Block,
}

fn typed(n: &Now, run: f32) -> String {
    let (value, unit) = (said(n, "value"), said(n, "unit"));
    let word =
        unit.chars().count() > 2 && unit.starts_with(|c: char| c.is_alphabetic() || c == '/');
    let unit = if word && !value.is_empty() {
        format!(" {unit}")
    } else {
        unit.to_string()
    };
    match Figure::read(value) {
        Some(f) => format!("{}{}{}{unit}", f.before, f.at(run), f.after),
        None => format!("{value}{unit}"),
    }
}

// How full the ring is: 4.8 / 5 is almost full, and anything else is out of a hundred.
fn share(n: &Now) -> f32 {
    let all = format!("{}{}", said(n, "value"), said(n, "unit"));
    let (value, whole) = all.split_once('/').unwrap_or((&all, "100"));
    let read = |t: &str| Figure::read(t).map(|f| f.value).unwrap_or(0.0);
    match read(whole) {
        whole if whole > 0.0 => (read(value) / whole).clamp(0.0, 1.0) as f32,
        _ => 0.0,
    }
}

fn card(n: &Now) -> Card {
    let [w, h] = page(n);
    let (wide, tall) = (beside([w, h]), h > w * 1.35);
    let flat = !wide && !tall;
    let own = if flat { w - 152.0 } else { 520.0 };
    let column = if flat { own * 0.5 } else { own - 2.0 * PAD };
    let set = |text: &str, s: Style, size: f32, high: f32, rows: usize| {
        let room = Room {
            wide: if flat {
                own - column - 2.0 * PAD
            } else {
                column
            },
            high,
            rows,
        };
        Block::fit(Text::new(s, text), size, room, Align::Left)
    };
    let number = set(&typed(n, 1.0), BIG, 150.0, 165.0, 1);
    let label = set(said(n, "label"), WORDS, 34.0, 210.0, 5);
    let words = number.high + label.high + if label.empty() { 0.0 } else { 8.0 };
    let high = match flat {
        true => words.max(CHART) + 2.0 * PAD,
        false => CHART + 26.0 + words + 2.0 * PAD + number.stands_out()[0],
    };
    let k = match (wide, tall) {
        (true, _) => (0.271 * w / own).min(0.86 * h / high).min(1.0),
        (_, true) => 1.3,
        _ => 1.0,
    };
    Card {
        size: [own, high],
        k,
        flat,
        column,
        number,
        label,
    }
}

pub fn tell(n: &Now) -> State {
    let c = card(n);
    let p = place(n, true, c.size[1] * c.k);
    let e = n.c.hold(0.2, 1.3, 4.4, 5.3);
    State {
        dark: 0.8 * e,
        sheen_at: 0.2,
        ..stand(n, &p, true, e)
    }
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let t = n.c.t;
    let e = over(n.c.smooth(0.8, 1.7), 0.6) * (1.0 - n.c.smooth(4.2, 4.8));
    let c = card(n);
    // The final number keeps its place in the atlas from the first frame on.
    let (number, label) = (pen.adopt(c.number), pen.adopt(c.label));
    pen.stock("0123456789", BIG, number.size);
    let Some(tone) = n.o.colour("colour").filter(|_| e > 0.0) else {
        return;
    };
    let p = place(n, true, c.size[1] * c.k);
    let [w, h] = c.size;
    let (x, y) = match p.beside {
        true => (p.free[0], (p.page[1] - h * c.k) / 2.0),
        false => ((p.page[0] - w * c.k) / 2.0, p.free[1]),
    };
    pen.alpha = clamp01(e * 1.4);
    pen.shift(x, y + (1.0 - e) * 120.0);
    pen.scale(c.k, c.k);
    pen.card(sized(0.0, 0.0, w, h), 32.0, PAPER, 1.0);
    let wide = if c.flat {
        c.column - PAD * 1.5
    } else {
        c.column
    };
    let top = if c.flat { (h - CHART) / 2.0 } else { PAD };
    chart(
        pen,
        n.o.pick("chart"),
        [PAD, top, wide, CHART],
        t,
        share(n),
        tone,
    );
    let words = number.high + label.high + if label.empty() { 0.0 } else { 8.0 };
    let (x, y) = match c.flat {
        true => (c.column + PAD, (h - words) / 2.0),
        false => (PAD, h - PAD - words),
    };
    let run = ease(t, 1.2, 1.6);
    let (column, back) = (number.wide.max(label.wide), from_right(&[&number, &label]));
    if run >= 1.0 {
        let x = x + number.inset(column, back);
        pen.write(&number, x, y + number.high / 2.0, INK);
    } else if !number.empty() {
        let room = Room {
            wide: 1e6,
            high: 1e6,
            rows: 1,
        };
        let now = pen.set(&typed(n, run), BIG, number.size, room, Align::Left);
        let x = x + now.inset(column, back);
        pen.write(&now, x, y + number.high / 2.0, INK);
    }
    up(
        pen,
        &label,
        [x + label.inset(column, back), y + words - label.high / 2.0],
        QUIET,
        |_| 1.0,
    );
}
