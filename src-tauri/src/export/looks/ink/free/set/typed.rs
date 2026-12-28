use super::said::{Count, Run};
use super::{accented, style};
use crate::edit::words::ink::Face;
use crate::edit::words::Words;
use crate::export::looks::ink::letters::text::order::order;
use crate::export::looks::ink::letters::text::{aired, Style, Text};
use std::ops::Range;

// Words that no line break may part, from one run.
#[derive(Clone, Debug)]
pub struct Held {
    pub run: usize,
    pub words: Range<usize>,
    pub wide: f32,
    pub gap: f32,
}

pub struct Piece {
    pub text: Text,
    pub k: f32,
    pub accent: bool,
    pub gap: bool,
    pub count: Option<usize>,
}

pub type Broken = Vec<(Range<usize>, f32)>;

// The parts of one typed line, measured in ems of the plain letters.
pub struct Typed {
    pub pieces: Vec<Piece>,
    pub held: Vec<Held>,
    pub back: bool,
    // Whether letters set close leave their words apart.
    pub airy: bool,
}

const SMALLEST_LINE: f32 = 0.78;

impl Typed {
    pub fn of(runs: &[Run], w: &Words, counts: &mut Vec<Count>) -> Typed {
        let plain = style(&w.face);
        let mut pieces = Vec::new();
        for r in runs {
            let own = if r.accent {
                accented(&w.face, &w.accent)
            } else {
                plain
            };
            let count = r.count.clone().map(|c| {
                counts.push(c);
                counts.len() - 1
            });
            pieces.push(Piece {
                text: Text::new(own, &r.text),
                k: if r.accent { w.accent.size } else { 1.0 },
                accent: r.accent,
                gap: r.gap,
                count,
            });
        }
        let whole: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
        let back = Text::new(plain, &whole.join(" ")).back;
        let mut out = Typed {
            pieces,
            held: Vec::new(),
            back,
            airy: false,
        };
        out.hold(plain);
        out
    }

    pub fn air(&mut self) {
        self.airy = true;
        self.pieces.iter_mut().for_each(|p| p.text.air());
    }

    // A break is allowed between words, but not between runs that stand right next to each other.
    pub fn hold(&mut self, plain: Style) {
        let gap = |g: f32, track: f32| if self.airy { aired(g, track) } else { g };
        let space = plain.face().glyph(' ').map_or(0.25, |g| g.wide) + plain.track;
        let space = gap(space, plain.track);
        self.held.clear();
        for (run, p) in self.pieces.iter().enumerate() {
            let mut from = 0;
            while from < p.text.words.len() {
                let (to, wide) = p.text.held(from);
                let gap = match from {
                    0 if run == 0 => 0.0,
                    0 if p.gap => space,
                    0 => -1.0,
                    _ => p.text.words[from].gap * p.k,
                };
                self.held.push(Held {
                    run,
                    words: from..to,
                    wide: wide * p.k,
                    gap,
                });
                from = to;
            }
        }
    }

    // How far from here to the next place where the line may break, and how wide that is.
    pub fn next(&self, from: usize) -> (usize, f32) {
        let more = self.held[from + 1..].iter().take_while(|h| h.gap < 0.0);
        let to = from + 1 + more.count();
        (to, self.held[from..to].iter().map(|h| h.wide).sum())
    }

    pub fn widest(&self) -> f32 {
        let (mut from, mut most) = (0, 0.0f32);
        while from < self.held.len() {
            let (to, wide) = self.next(from);
            (from, most) = (to, most.max(wide));
        }
        most
    }

    pub fn broken(&self, most: f32) -> Broken {
        let mut out: Broken = Vec::new();
        let mut from = 0;
        while from < self.held.len() {
            let (gap, (to, wide)) = (self.held[from].gap.max(0.0), self.next(from));
            match out.last_mut() {
                Some((r, x)) if *x + gap + wide <= most + 1e-3 => {
                    *x += gap + wide;
                    r.end = to;
                }
                _ => out.push((from..to, wide)),
            }
            from = to;
        }
        out
    }

    // The lines that are as even as they can be without being more than they have to.
    pub fn even(&self, most: f32) -> Broken {
        let lines = self.broken(most);
        let (mut lo, mut hi) = (self.widest(), most.max(self.widest()));
        for _ in 0..12 {
            let mid = (lo + hi) / 2.0;
            if self.broken(mid).len() > lines.len() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.broken(hi)
    }

    // Where the words of a line stand, from its left end, in the order the eye sees them.
    pub fn places(&self, on: Range<usize>) -> Vec<(usize, usize, f32)> {
        let mut items = Vec::new();
        for (i, h) in self.held[on].iter().enumerate() {
            let p = &self.pieces[h.run];
            let deep = |v: u8| if self.back && v == 0 { 2 } else { v };
            for word in h.words.clone() {
                let w = &p.text.words[word];
                let gap = if word == h.words.start {
                    h.gap.max(0.0)
                } else {
                    w.gap * p.k
                };
                if i > 0 || word > h.words.start {
                    let air = if word == 0 {
                        self.back as u8
                    } else {
                        deep(w.air)
                    };
                    items.push((air, gap, None));
                }
                items.push((deep(w.level), w.wide * p.k, Some((h.run, word))));
            }
        }
        let levels: Vec<u8> = items.iter().map(|i| i.0).collect();
        let (mut x, mut out) = (0.0, Vec::new());
        for i in order(&levels) {
            let (_, wide, word) = items[i];
            out.extend(word.map(|(run, word)| (run, word, x)));
            x += wide;
        }
        out.sort_by_key(|(run, word, _)| (*run, *word));
        out
    }

    pub fn tall(&self, on: Range<usize>) -> f32 {
        let one = |h: &Held| self.pieces[h.run].k * self.pieces[h.run].text.style.leap;
        self.held[on].iter().map(one).fold(0.0, f32::max)
    }
}

pub struct Fit {
    pub size: f32,
    pub lines: Broken,
}

// Another line comes before smaller letters.
pub fn kept(all: &[Typed], f: &Face, wide: f32) -> Vec<Fit> {
    let longest = all.iter().map(Typed::widest).fold(0.05, f32::max) - f.space;
    let size = (f.size * 1080.0).min(wide / longest);
    let fit = |t: &Typed| Fit {
        size,
        lines: t.even(wide / size + f.space),
    };
    all.iter().map(fit).collect()
}

// How large the letters are and where the lines break. With `fill` every line gets a size of its own.
pub fn fitted(all: &[Typed], f: &Face, wide: f32, ring: bool) -> Vec<Fit> {
    let size = f.size * 1080.0;
    let one = |t: &Typed| t.broken(f32::MAX);
    if f.fill {
        let fit = |t: &Typed| {
            let lines = one(t);
            let long = lines.first().map_or(1.0, |l| l.1 - f.space);
            let size = (wide / long.max(0.05)).min(1080.0);
            Fit { size, lines }
        };
        return all.iter().map(fit).collect();
    }
    let longest = all.iter().map(Typed::widest).fold(0.05, f32::max) - f.space;
    let line = |t: &Typed| one(t).first().map_or(0.0, |l| l.1 - f.space);
    let whole = all.iter().map(line).fold(0.05, f32::max);
    // Rather a little smaller than one more line with a single word on it.
    let size = match wide / whole {
        s if ring || s >= size * SMALLEST_LINE => size.min(s),
        _ => size.min(wide / longest),
    };
    let fit = |t: &Typed| Fit {
        size,
        lines: t.even(wide / size + f.space),
    };
    all.iter().map(fit).collect()
}
