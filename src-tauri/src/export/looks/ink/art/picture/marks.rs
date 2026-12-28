use super::super::draw::words::{face, font, wide, write, Line};
use super::super::live::Live;
use super::laid::Laid;
use crate::edit::art::part::film::{Mark, Marks};
use crate::edit::art::part::Part;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::{mix, soft};
use crate::export::looks::ink::pen::paint::{hex, on, Paint, Rgb};
use crate::export::looks::ink::pen::print::Print;
use crate::export::looks::ink::pen::Pen;

const YELLOW: Rgb = hex(0xffe14d);
const LEAST: f32 = 0.05;

// How far the marks of this kind have come, 0 to 1.
pub fn come(p: &Part, l: &Live, kind: Marks) -> f32 {
    let all = p.shown.marks.iter().filter(|m| m.kind == kind);
    let one = |m: &Mark| soft(((l.t - m.at.secs) / m.secs.max(LEAST)).clamp(0.0, 1.0));
    all.map(one).fold(0.0, f32::max)
}

// How much of each box a pen has run over that goes from the first to the last at one speed.
fn swept(boxes: &[[f32; 4]], much: f32) -> Vec<f32> {
    let long = |b: &[f32; 4]| (b[2] - b[0]).max(0.0);
    let all: f32 = boxes.iter().map(long).sum();
    let mut left = much * all;
    let mut out = Vec::with_capacity(boxes.len());
    for b in boxes {
        let own = long(b).max(1e-3);
        out.push(soft((left / own).clamp(0.0, 1.0)));
        left -= own;
    }
    out
}

fn name(pen: &mut Pen, l: &Live, text: &str, [x, y]: [f32; 2], size: f32, tone: Rgb) {
    let style = face(font(l, ""), 700, size);
    let long = wide(text, style, size);
    let (w, h) = (long + size * 0.9, size * 1.5);
    pen.fill([x, y - h, x + w, y], size * 0.28, tone);
    let line = Line {
        text,
        style,
        size,
        side: Side::Left,
        wide: None,
        high: None,
    };
    let at = [x + size * 0.45, y - h / 2.0];
    write(pen, &line, at, Paint::from(on(tone)), 0.0);
}

fn frame(pen: &mut Pen, l: &Live, b: [f32; 4], tone: Rgb, (q, text): (f32, &str)) {
    let (w, h) = (b[2] - b[0], b[3] - b[1]);
    let out = mix(0.22, 0.0, q) * w.min(h);
    let on = [b[0] - out, b[1] - out, b[2] + out, b[3] + out];
    let line = (w.min(h) * 0.035).clamp(2.5, 6.0);
    pen.apart(|pen| {
        pen.alpha *= (q * 2.0).min(1.0);
        pen.frame(on, line * 2.5, line, tone);
        if !text.is_empty() {
            let size = (h * 0.2).clamp(16.0, 34.0);
            name(pen, l, text, [on[0] - line / 2.0, on[1] - line], size, tone);
        }
    });
}

// Draws the marks of a picture. `lay` draws the picture itself once more: a felt pen darkens what lies under it, and
// a place in focus is the picture as it is.
pub fn draw(
    pen: &mut Pen,
    p: &Part,
    l: &Live,
    at: &Laid,
    how: &Print,
    lay: &dyn Fn(&mut Pen, &Print),
) {
    for m in &p.shown.marks {
        let t = l.t - m.at.secs;
        if t <= 0.0 {
            continue;
        }
        let much = (t / m.secs.max(LEAST)).clamp(0.0, 1.0);
        let tone = match m.tone.is_empty() {
            true => YELLOW,
            false => l.ink(&m.tone),
        };
        let boxes: Vec<[f32; 4]> = m.on.iter().map(|b| at.place(*b)).collect();
        let there = |b: &[f32; 4]| b[2] - b[0] > 0.5 && b[3] - b[1] > 0.5;
        let swept = swept(&boxes, much);
        for (i, (&b, q)) in boxes.iter().zip(swept).enumerate() {
            if !there(&b) {
                continue;
            }
            let high = b[3] - b[1];
            let run = [b[0], b[1], mix(b[0], b[2], q), b[3]];
            match m.kind {
                Marks::Marker if q > 0.0 => lay(
                    pen,
                    &Print {
                        shown: Some((run, high * 0.1)),
                        light: tone,
                        ..*how
                    },
                ),
                Marks::Under if q > 0.0 => {
                    let line = (high * 0.1).clamp(2.5, 9.0);
                    let y = b[3] + line * 0.6;
                    pen.fill([run[0], y, run[2], y + line], line / 2.0, tone);
                }
                Marks::Frame => {
                    let each = (much * boxes.len() as f32 - i as f32).clamp(0.0, 1.0);
                    let text = m.names.get(i).map_or("", String::as_str);
                    if each > 0.0 {
                        frame(pen, l, b, tone, (soft(each), text));
                    }
                }
                Marks::Focus => lay(
                    pen,
                    &Print {
                        shown: Some((b, high * 0.12)),
                        alpha: soft(much),
                        ..*how
                    },
                ),
                _ => {}
            }
        }
    }
}
