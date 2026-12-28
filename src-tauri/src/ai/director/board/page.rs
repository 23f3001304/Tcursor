use super::pencil::{frame, wrapped, Edges, Paper, Pencil, Tone, P};
use super::things::{draw, middle, outlines, Spot, LEAD};
use super::{Board, Frame, Of};
use crate::ai::director::draft::time::{say, to_ms};
use crate::ai::director::eyes::Frame as Picture;

const WIDE: u32 = 1920;
const EDGE: f32 = 28.0;
const GAP: f32 = 26.0;
const NOTE_PX: f32 = 16.0;
const NAME_PX: f32 = 19.0;
const RULE_PX: f32 = 24.0;
const LINE: f32 = 1.28;
// Lines of writing below a frame.
const LINES: usize = 5;
const TALLEST_PAGE: f32 = 1900.0;
const TALLEST: f32 = 400.0;
const DESK: Tone = [236, 232, 223];
const PAPER: Tone = [250, 248, 243];
// Everything that moves is drawn in the second colour.
const MOVES: Tone = [24, 92, 214];
const QUIET: Tone = [92, 94, 100];

fn moving(wide: f32) -> Pencil {
    Pencil {
        tone: MOVES,
        wide,
        much: 0.95,
        loose: 0.6,
    }
}

// One main frame as a sketch, with the way of the camera in it.
fn sketch(paper: &mut Paper, f: &Frame, e: Edges, sheet: [f32; 2]) {
    let spot = Spot {
        at: [e[0], e[1]],
        by: (e[2] - e[0]) / sheet[0],
    };
    paper.fill(&frame(e), PAPER, 1.0);
    paper.within(e, |p| {
        let mut all: Vec<_> = f.things.iter().collect();
        all.sort_by_key(|t| t.deep);
        for (i, t) in all.iter().enumerate() {
            draw(p, t, &spot, i as f32 * 1.9 + f.at);
        }
        if let Some(to) = f.to {
            let to = spot.edges(to);
            p.line(&frame(to), &moving(2.4), 1.0);
            for (x, y) in [(0, 1), (2, 1), (2, 3), (0, 3)] {
                p.arrow([e[x], e[y]], [to[x], to[y]], &moving(2.0));
            }
        }
    });
    let edge = Pencil {
        tone: LEAD,
        wide: 2.0,
        much: 1.0,
        loose: 0.0,
    };
    paper.line(&frame(e), &edge, 0.0);
}

// How one frame turns into the next: what is still there, from where it was to where it goes.
fn turn(paper: &mut Paper, b: &Board, i: usize, e: Edges) {
    let spot = Spot {
        at: [e[0], e[1]],
        by: (e[2] - e[0]) / b.sheet[0],
    };
    let over = b.over(i);
    paper.fill(&frame(e), PAPER, 0.6);
    if over.is_empty() {
        let own = Spot {
            at: middle(e),
            by: 1.0,
        };
        paper.note(
            [own.at[0] - 30.0, own.at[1] + 5.0],
            NOTE_PX,
            "nothing",
            MOVES,
        );
        paper.line(&frame(e), &moving(1.0), 0.0);
        return;
    }
    paper.within(e, |p| {
        for (k, (was, now)) in over.iter().enumerate() {
            let (a, z) = (spot.edges(was.at), spot.edges(now.at));
            let old = Pencil {
                tone: QUIET,
                wide: 1.3,
                much: 0.9,
                loose: 0.4,
            };
            for o in outlines(was, a) {
                p.dashes(&o, &old, k as f32);
            }
            for o in outlines(now, z) {
                p.line(&o, &moving(1.6), k as f32);
            }
            p.arrow(middle(a), middle(z), &moving(1.8));
        }
    });
    paper.line(&frame(e), &moving(1.0), 0.0);
}

fn lines(paper: &mut Paper, at: P, px: f32, wide: f32, most: usize, text: &str, tone: Tone) -> f32 {
    let all = wrapped(text, px, wide, most);
    for (i, s) in all.iter().enumerate() {
        paper.note([at[0], at[1] + px * LINE * i as f32], px, s, tone);
    }
    at[1] + px * LINE * all.len() as f32
}

fn secs(f: &Frame) -> String {
    say(to_ms(f.at as f64).unwrap_or_default())
}

struct Cells {
    across: usize,
    wide: f32,
    frame: P,
    turn: P,
}

fn cells(sheet: [f32; 2]) -> Cells {
    let ratio = sheet[1] / sheet[0].max(1.0);
    let across = if ratio < 1.0 { 3 } else { 4 };
    let wide = (WIDE as f32 - EDGE * 2.0 - GAP * (across - 1) as f32) / across as f32;
    let w = (wide * 0.68).min(TALLEST / ratio);
    let t = (wide - w - 12.0).min(w * 0.44);
    Cells {
        across,
        wide,
        frame: [w, w * ratio],
        turn: [t, t * ratio],
    }
}

fn cell(paper: &mut Paper, b: &Board, i: usize, [x, y]: P, c: &Cells) {
    let (f, [w, h]) = (&b.frames[i], c.frame);
    sketch(paper, f, [x, y, x + w, y + h], b.sheet);
    let own = c.wide - 6.0;
    let mut at = y + h + NAME_PX * 1.15;
    let name = format!("{} {}: {} s   {}", i + 1, f.id, secs(f), f.because);
    at = lines(paper, [x, at], NAME_PX, own, 1, &name, LEAD);
    at = lines(paper, [x, at], NOTE_PX, own, 2, &f.see, LEAD);
    at = lines(
        paper,
        [x, at],
        NOTE_PX,
        own,
        1,
        &format!("Light: {}", f.light),
        QUIET,
    );
    if !f.camera.is_empty() {
        lines(
            paper,
            [x, at],
            NOTE_PX,
            own,
            1,
            &format!("Camera: {}", f.camera),
            MOVES,
        );
    }
    if i + 1 < b.frames.len() {
        let (tx, [tw, th]) = (x + w + 12.0, c.turn);
        turn(paper, b, i, [tx, y, tx + tw, y + th]);
        let room = ((h - th) / (NOTE_PX * LINE)) as usize;
        let from = [tx, y + th + NOTE_PX * 1.25];
        lines(
            paper,
            from,
            NOTE_PX,
            c.wide - w - 14.0,
            room.max(1),
            &f.next,
            MOVES,
        );
    }
}

fn told(b: &Board) -> Vec<String> {
    let own = b.story.lines().into_iter().filter(|l| !l.1.is_empty());
    own.map(|(name, s)| format!("{name}: {s}")).collect()
}

// The whole sketch, as many pages as it needs.
pub fn pages(b: &Board) -> Vec<Picture> {
    let c = cells(b.sheet);
    let row = c.frame[1] + NAME_PX * LINE + NOTE_PX * LINE * (LINES - 1) as f32 + GAP;
    let story: Vec<String> = told(b);
    let head = EDGE + RULE_PX * LINE * 2.0 + NOTE_PX * LINE * story.len() as f32;
    let per = c.across * ((TALLEST_PAGE - head) / row).max(1.0) as usize;
    let n = b.frames.len();
    (0..n.div_ceil(per))
        .map(|k| {
            let own = k * per..((k + 1) * per).min(n);
            let rows = own.len().div_ceil(c.across);
            let high = head + row * rows as f32 + EDGE * 0.5;
            let mut paper = Paper::new(WIDE, high as u32, DESK);
            let from = [EDGE, EDGE + RULE_PX * 0.7];
            let room = WIDE as f32 - EDGE * 2.0;
            let mut y = lines(&mut paper, from, RULE_PX, room, 2, &b.rule, LEAD);
            for s in &story {
                y = lines(&mut paper, [EDGE, y], NOTE_PX, room, 1, s, QUIET);
            }
            for (j, i) in own.enumerate() {
                let x = EDGE + (j % c.across) as f32 * (c.wide + GAP);
                let y = head + (j / c.across) as f32 * row;
                cell(&mut paper, b, i, [x, y], &c);
            }
            paper.on
        })
        .collect()
}

// One frame alone, to be laid beside the finished picture.
pub fn alone(b: &Board, i: usize, wide: u32) -> Picture {
    let high = (wide as f32 * b.sheet[1] / b.sheet[0]).round();
    let mut paper = Paper::new(wide, high as u32, PAPER);
    sketch(
        &mut paper,
        &b.frames[i],
        [0.0, 0.0, wide as f32, high],
        b.sheet,
    );
    paper.on
}

pub fn only_letters(f: &Frame) -> bool {
    f.things.iter().all(|t| t.of == Of::Letters)
}
