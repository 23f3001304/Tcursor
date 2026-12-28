use crate::export::looks::core::space::{clamp01, over, put, smooth, within, P2};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::inside;
use crate::export::looks::ink::kit::{plain, said};
use crate::export::looks::ink::letters::block::{Align, Room};
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{on, Rgb, INK, PAPER};
use crate::export::looks::ink::pen::Pen;

const STAYS: f32 = 4.2;
const FADE: f32 = 0.35;
const LABEL: Style = plain(620, -0.012, 1.14);
const NUMBER: Style = plain(760, -0.02, 1.0);
const DIGITS: &str = "0123456789";

struct Step<'a> {
    number: usize,
    words: &'a str,
    at: P2,
    age: f32,
    // How much of it is still there: it goes at the end, and when the next click is close by.
    left: f32,
}

// Every click gets a number, and the first two get words as well.
pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let (r, Some(tone)) = (30.0 + 22.0 * n.s, n.o.colour("colour")) else {
        return;
    };
    pen.stock(DIGITS, NUMBER, r * 1.15);
    let words = match n.o.is("look", "only-numbers") {
        true => ["", ""],
        false => [said(n, "w1"), said(n, "w2")],
    };
    pen.stock_all(words.into_iter(), LABEL, r * 0.86);
    let at: Vec<P2> = n
        .clicks
        .iter()
        .map(|h| put(&pen.page.on_window, h.at))
        .collect();
    let end = n.c.len - n.c.run;
    for (i, h) in n.clicks.iter().enumerate() {
        let near = |j: &usize| (at[*j][0] - at[i][0]).hypot(at[*j][1] - at[i][1]) < r * 5.0;
        let next = (i + 1..at.len())
            .find(near)
            .map_or(STAYS, |j| h.age - n.clicks[j].age);
        let left = clamp01(1.0 - (h.age - next.min(STAYS)) / FADE).min(clamp01(end / FADE));
        let step = Step {
            number: i + 1,
            words: words.get(i).copied().unwrap_or(""),
            at: at[i],
            age: h.age,
            left: smooth(left, 0.0, 1.0),
        };
        pen.apart(|pen| draw(pen, &step, r, tone));
    }
}

fn draw(pen: &mut Pen, s: &Step, r: f32, tone: Rgb) {
    let ([w, h], [cx, cy], t) = (pen.page.size, s.at, s.age);
    let seen = (-r..w + r).contains(&cx) && (-r..h + r).contains(&cy);
    if !seen || t < 0.0 || s.left <= 0.0 {
        return;
    }
    let ring = clamp01(t / 0.7);
    pen.apart(|pen| {
        pen.alpha = (1.0 - ring) * s.left;
        pen.ring([cx, cy], 14.0 + 70.0 * ring, 6.0, tone);
    });
    let e = smooth(t, 0.0, 0.45);
    // Above the click, or below it when there is no room; the words go to where there is more.
    let above = cy - 2.0 * r - 70.0 > 0.0;
    let y = cy + if above { -r - 46.0 } else { r + 56.0 };
    let y = within(y, r + 16.0, h - r - 16.0);
    let x = within(cx, r + 24.0, w - r - 24.0);
    let right = cx < w * 0.56;
    let free = if right { w - x } else { x } - 24.0;
    let room = Room {
        wide: free - r * 2.0,
        high: r * 5.0,
        rows: 4,
    };
    let align = if right { Align::Left } else { Align::Right };
    let label = pen.set(s.words, LABEL, r * 0.86, room, align);
    pen.alpha = s.left;
    if !label.empty() {
        let q = smooth(t, 0.15, 0.65);
        let full = r + (label.wide + r * 1.05) * q;
        let half = (label.high / 2.0 + r * 0.42).max(r);
        let (x0, x1) = if right {
            (x - r, x + full)
        } else {
            (x - full, x + r)
        };
        let half = r + (half - r) * q;
        let card = [x0, y - half, x1, y + half];
        pen.card(card, r, PAPER, q);
        let at = if right { x + r * 1.45 } else { x - r * 1.45 };
        let p = smooth(t, 0.35, 0.85);
        inside(pen, &label, [at, y], INK, |_| p, card);
    }
    let k = 0.4 + 0.6 * over(e, 2.4);
    pen.alpha = (e * 3.0).min(1.0) * s.left;
    pen.shift(x, y);
    pen.scale(k, k);
    pen.card([-r, -r, r, r], r, tone, 0.8);
    let one = Room {
        wide: r * 1.5,
        high: r * 2.0,
        rows: 1,
    };
    let number = pen.set(&s.number.to_string(), NUMBER, r * 1.15, one, Align::Middle);
    pen.write(&number, 0.0, 0.0, on(tone));
}
