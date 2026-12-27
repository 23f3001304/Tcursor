use crate::export::looks::core::space::{clamp01, mix, over};
use crate::export::looks::core::state::{Now, Spoken, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::style;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::shape::needs;
use crate::export::looks::ink::letters::text::{Style, Text, Word};
use crate::export::looks::ink::pen::paint::{hex, on, Paint, Rgb, PAPER};
use crate::export::looks::ink::pen::shapes::about;
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Edge, Pen, FILL};
use std::borrow::Cow;
use std::ops::Range;

const LATER: Rgb = hex(0x93a1bb);
const BAR: Rgb = hex(0x0c1424);
const RIM: Rgb = hex(0x080e1c);
// A pause this long ends a line, and so does this many words without one.
const PAUSE: f32 = 0.7;
const MOST: usize = 48;
const FADE: f32 = 0.12;

// The user's own words, spread over the block; else what is said in the recording.
fn words<'a>(n: &Now<'a>) -> Cow<'a, [Spoken]> {
    let own: Vec<&str> = said(n, "text").split_whitespace().collect();
    if own.is_empty() {
        return Cow::Borrowed(n.words);
    }
    let ends = (n.c.len * 0.08).min(0.4);
    let all: usize = own.iter().map(|w| w.chars().count() + 2).sum();
    let each = (n.c.len - 2.0 * ends) / all as f32;
    let mut at = ends;
    let one = |w: &&str| {
        let from = at;
        at += (w.chars().count() + 2) as f32 * each;
        Spoken {
            text: w.to_string(),
            from,
            to: at,
        }
    };
    Cow::Owned(own.iter().map(one).collect())
}

fn ends(w: &str) -> bool {
    w.ends_with(['.', '!', '?', '…', '。', '！', '？', '।'])
}

// The words that belong together around `i`: from one pause, or one full stop, to the next.
fn run(all: &[Spoken], i: usize) -> Range<usize> {
    let splits = |j: usize| {
        let (a, b) = (&all[j - 1], &all[j]);
        j.is_multiple_of(MOST) || b.from - a.to > PAUSE || ends(&a.text)
    };
    let from = (1..=i).rev().find(|&j| splits(j)).unwrap_or(0);
    let to = (i + 1..all.len()).find(|&j| splits(j)).unwrap_or(all.len());
    from..to
}

struct Row {
    words: Range<usize>,
    from: f32,
    to: f32,
    // Whether the lines before and after it follow at once.
    joined: [bool; 2],
}

// The line of words that is on at this moment.
fn row(all: &[Spoken], t: f32, s: Style, most: f32) -> Option<Row> {
    let i = all.partition_point(|w| w.from <= t + FADE).checked_sub(1)?;
    let part = run(all, i);
    let gap = s.face().glyph(' ').map_or(0.25, |g| g.wide) + s.track;
    let (mut words, mut wide) = (part.start..part.start, 0.0);
    for j in part.clone() {
        let text = Text::new(s, &all[j].text);
        let w: f32 = text.words.iter().map(|w| w.gap + w.wide).sum();
        if wide > 0.0 && wide + w > most {
            if i < j {
                break;
            }
            (words, wide) = (j..j, 0.0);
        }
        words.end = j + 1;
        wide += w.max(gap);
    }
    let (from, last) = (all[words.start].from, all[words.end - 1].to);
    let next = all.get(words.end).map_or(f32::MAX, |w| w.from);
    let before = words.start.checked_sub(1).map_or(f32::MIN, |j| all[j].to);
    let follows = next - last < PAUSE;
    let to = if follows { next - FADE } else { last + 0.45 };
    (t < to).then_some(Row {
        from: from - FADE,
        to,
        joined: [from - before < PAUSE, follows],
        words,
    })
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let (all, t, s, look) = (words(n), n.c.run, style(&n.o), n.o.pick("look"));
    let size = 50.0 + 44.0 * n.s;
    // Letters with a dark rim need more air between them.
    let s = Style {
        track: s.track + if look > 0 { 0.04 } else { 0.0 },
        ..s
    };
    let wide = if pen.page.wide() {
        pen.page.size[0] * 0.6
    } else {
        pen.page.inner() - size * 1.1
    };
    // Shaped letters take more room in the atlas than an alphabet does: only this sentence's are kept.
    let now = all
        .partition_point(|w| w.from <= t + FADE)
        .saturating_sub(1);
    let near = all.get(now).map_or(0..0, |_| run(&all, now));
    let kept = all.iter().enumerate();
    let kept = kept.filter(|(i, w)| near.contains(i) || !needs(&w.text));
    pen.stock_all(kept.map(|(_, w)| w.text.as_str()), s, size);
    let Some(row) = row(&all, t, s, wide / size) else {
        return;
    };
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let on_row = &all[row.words.clone()];
    let line = Room {
        wide,
        high: size * 3.0,
        rows: 1,
    };
    let text: Vec<&str> = on_row.iter().map(|w| w.text.trim()).collect();
    let b = pen.set(&text.join(" "), s, size, line, Align::Middle);
    let fade = |by: f32, joined: bool| if joined { 1.0 } else { clamp01(by / FADE) };
    let seen = fade(t - row.from, row.joined[0]).min(fade(row.to - t, row.joined[1]));
    pen.alpha = seen.min(n.c.edge(FADE));
    let h = pen.page.size[1];
    let (z, x) = (b.size, pen.page.mid()[0]);
    let y = [h * 0.861, h * 0.5, h * 0.139][n.o.pick("place").min(2)];
    if look == 0 {
        let at = about([x, y], b.wide + z * 1.1, z * 1.72);
        pen.shade(at, z * 0.4, 24.0, 18.0, 0.24);
        pen.fill(at, z * 0.4, Paint::from(BAR).thin(0.88));
    } else {
        pen.cast(&b, 0..b.spots.len(), x, y, Shade::of(PAPER, 1.0));
    }
    let spans = spans(&b, &text);
    let here = on_row.iter().rposition(|w| w.from <= t);
    let here = here.filter(|&i| t < on_row[i].to || i + 1 < on_row.len());
    let p = here.map_or(0.0, |i| over(clamp01((t - on_row[i].from) / 0.16), 2.0));
    if let Some(at) = here.filter(|_| look == 1).map(|i| b.span(spans[i].clone())) {
        let [up, down] = b.reach(0.64);
        let at = [
            x + at[0] - z * 0.17,
            y - up * p,
            x + at[1] + z * 0.17,
            y + down * p,
        ];
        pen.card(at, z * 0.24, tone, 0.6);
    }
    let rim = Edge {
        outer: z * 0.08,
        ..FILL
    };
    let grown = |i: usize| match Some(i) == here && look == 2 {
        true => mix(1.0, 1.14, p),
        false => 1.0,
    };
    if look > 0 {
        for (i, on) in spans.iter().enumerate() {
            if !(look == 1 && Some(i) == here) {
                word(pen, &b, on.clone(), [x, y], grown(i), rim, RIM);
            }
        }
    }
    for (i, on_word) in spans.iter().enumerate() {
        let c = match here {
            Some(h) if i == h && look == 1 => on(tone),
            Some(h) if i == h => tone,
            Some(h) if i > h && look == 0 => LATER,
            None if look == 0 && t < on_row[0].from => LATER,
            _ => PAPER,
        };
        word(pen, &b, on_word.clone(), [x, y], grown(i), FILL, c);
    }
}

// Which letters belong to each spoken word. A word can have several parts: only its first one stands behind a
// space.
fn spans(b: &Block, words: &[&str]) -> Vec<Range<usize>> {
    let first = |w: &&Word| w.gap > 0.0;
    let mut parts = Vec::with_capacity(words.len());
    let (mut to, mut spot) = (0, 0);
    for w in words {
        let mut own = Text::new(b.text.style, w)
            .words
            .iter()
            .filter(first)
            .count();
        let from = spot;
        while b.text.words.get(to).is_some_and(|w| own > 0 || !first(&w)) {
            own -= first(&&b.text.words[to]) as usize;
            to += 1;
        }
        while spot < b.spots.len() && b.spots[spot].word < to {
            spot += 1;
        }
        parts.push(from..spot);
    }
    parts
}

fn word(pen: &mut Pen, b: &Block, on: Range<usize>, [x, y]: [f32; 2], k: f32, e: Edge, c: Rgb) {
    let [x0, x1] = b.span(on.clone());
    let mid = (x0 + x1) / 2.0;
    pen.apart(|pen| {
        pen.shift(x + mid, y);
        pen.scale(k, k);
        pen.some(b, on, -mid, 0.0, e, c);
    });
}
