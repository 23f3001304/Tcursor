use super::text::Text;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Middle,
    Right,
}

// How much space there is, and how many lines at most.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub wide: f32,
    pub high: f32,
    pub rows: usize,
}

// A letter in its place. `x` is its left edge and `y` the middle of its line, from the block's anchor.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub letter: usize,
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub word: usize,
    pub row: usize,
}

impl Spot {
    pub fn mid(&self) -> f32 {
        self.x + self.wide / 2.0
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub spots: Range<usize>,
    pub words: Range<usize>,
}

// Words set into lines. Its anchor is the middle of its height, at the left, middle or right by `align`.
#[derive(Clone, Debug)]
pub struct Block {
    pub text: Text,
    pub size: f32,
    pub wide: f32,
    pub high: f32,
    pub lines: Vec<Line>,
    pub spots: Vec<Spot>,
}

// A line count is only taken when it keeps this much of the wanted size; else one more line is tried.
const KEEP: f32 = 0.78;
const MOST_ROWS: usize = 40;

fn rows(text: &Text, most: f32, room: usize) -> Option<Vec<(Range<usize>, f32)>> {
    let track = text.style.track;
    let mut out: Vec<(Range<usize>, f32)> = Vec::new();
    let mut from = 0;
    while from < text.words.len() {
        let (gap, (to, wide)) = (text.words[from].gap, text.held(from));
        let full = out.len() == room;
        match out.last_mut() {
            Some((r, x)) if *x + gap + wide - track <= most + 1e-4 => {
                *x += gap + wide;
                r.end = to;
            }
            _ if full => return None,
            _ => out.push((from..to, wide)),
        }
        from = to;
    }
    for (_, x) in &mut out {
        *x -= track;
    }
    Some(out)
}

// The narrowest width, in ems, at which the words fill no more than `n` lines.
fn narrowest(text: &Text, n: usize) -> f32 {
    let all: f32 = text.words.iter().map(|w| w.gap + w.wide).sum();
    let mut lo = text.widest() - text.style.track;
    if n == 1 {
        return (all - text.words[0].gap - text.style.track).max(lo);
    }
    let mut hi = all.max(lo);
    lo = lo.max(all / n as f32 * 0.6);
    for _ in 0..14 {
        let mid = (lo + hi) / 2.0;
        match rows(text, mid, n) {
            Some(_) => hi = mid,
            None => lo = mid,
        }
    }
    hi
}

impl Block {
    // The words at `size`, in as few lines as they need. When they do not fit, they get smaller.
    pub fn fit(mut text: Text, size: f32, room: Room, align: Align) -> Block {
        let size = size.max(1.0);
        if text.empty() {
            return Block::set(text, size, Vec::new(), align);
        }
        text.split((room.wide / (size * 0.42)).max(1.5));
        let mut best = (0.0, 1);
        for n in 1..=room.rows.clamp(1, MOST_ROWS).min(text.words.len()) {
            let high = room.high / (n as f32 * text.style.leap);
            let s = size.min(room.wide / narrowest(&text, n)).min(high);
            if s > best.0 {
                best = (s, n);
            }
            if s >= size * KEEP || high < best.0 {
                break;
            }
        }
        let (size, n) = best;
        let lines = rows(&text, narrowest(&text, n) + 1e-3, n).unwrap_or_default();
        Block::set(text, size, lines, align)
    }

    // The words at `size` itself, in as many lines as they need. Only a word wider than a line makes
    // them smaller. For lists, where all parts have one size.
    pub fn at(mut text: Text, size: f32, wide: f32, align: Align) -> Block {
        if text.empty() {
            return Block::set(text, size, Vec::new(), align);
        }
        text.split((wide / (size * 0.42)).max(1.5));
        let size = size.min(wide / (text.widest() - text.style.track));
        let lines = rows(&text, wide / size, usize::MAX).unwrap_or_default();
        let lines = rows(&text, narrowest(&text, lines.len()) + 1e-3, lines.len()).unwrap_or(lines);
        Block::set(text, size, lines, align)
    }

    fn set(text: Text, size: f32, lines: Vec<(Range<usize>, f32)>, align: Align) -> Block {
        let step = text.style.leap * size;
        let high = lines.len() as f32 * step;
        let mut out = Block {
            size,
            wide: lines.iter().map(|l| l.1 * size).fold(0.0, f32::max),
            high,
            lines: Vec::with_capacity(lines.len()),
            spots: Vec::with_capacity(text.letters.len()),
            text,
        };
        for (row, (words, wide)) in lines.into_iter().enumerate() {
            let wide = wide * size;
            let y = (row as f32 + 0.5) * step - high / 2.0;
            let x0 = match align {
                Align::Left if out.text.back => out.wide - wide,
                Align::Left => 0.0,
                Align::Middle => -wide / 2.0,
                Align::Right => -wide,
            };
            let from = out.spots.len();
            let places = out.text.places(words.clone(), x0, size);
            for (word, x) in words.clone().zip(places) {
                let w = &out.text.words[word];
                out.spots.extend(w.letters.clone().map(|letter| {
                    let l = &out.text.letters[letter];
                    Spot {
                        letter,
                        x: x + l.x * size,
                        y,
                        wide: (l.wide - out.text.style.track) * size,
                        word,
                        row,
                    }
                }));
            }
            out.lines.push(Line {
                x: x0,
                y,
                wide,
                spots: from..out.spots.len(),
                words,
            });
        }
        out
    }

    pub fn empty(&self) -> bool {
        self.spots.is_empty()
    }

    // The letters of a word in its line.
    pub fn word(&self, line: &Line, word: usize) -> Range<usize> {
        let on = &self.spots[line.spots.clone()];
        let from = on.partition_point(|s| s.word < word);
        let to = on.partition_point(|s| s.word <= word);
        line.spots.start + from..line.spots.start + to
    }

    // The left and the right edge of these letters.
    pub fn span(&self, spots: Range<usize>) -> [f32; 2] {
        let all = &self.spots[spots];
        let edges = all.iter().map(|s| [s.x, s.x + s.wide]);
        let both = edges.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]);
        both.unwrap_or([0.0; 2])
    }

    // INVARIANT: the spots are the letters of the text, one for one and in its order.
    // The letters that hang together from this one on, if it is the first of them.
    pub fn whole(&self, spot: usize) -> Option<Range<usize>> {
        let piece = self.text.letters[spot].piece?;
        let on = &self.text.pieces[piece].letters;
        (on.start == spot).then(|| on.clone())
    }

    // The letters in the groups that have to move as one: each for itself, unless they hang together.
    pub fn units(&self) -> Vec<Range<usize>> {
        let (mut out, mut i) = (Vec::with_capacity(self.spots.len()), 0);
        while i < self.spots.len() {
            let on = self.whole(i).unwrap_or(i..i + 1);
            i = on.end;
            out.push(on);
        }
        out
    }

    // The middle of such a group.
    pub fn mid(&self, on: &Range<usize>) -> [f32; 2] {
        let first = &self.spots[on.start];
        if on.len() == 1 {
            return [first.mid(), first.y];
        }
        let [x0, x1] = self.span(on.clone());
        [(x0 + x1) / 2.0, first.y]
    }

    // Where it begins in a column whose texts are read from the right (`back`) or from the left.
    pub fn inset(&self, column: f32, back: bool) -> f32 {
        if back {
            column - self.wide
        } else {
            0.0
        }
    }

    // How far marks stand out of the block at its top and its bottom.
    pub fn stands_out(&self) -> [f32; 2] {
        let half = self.text.style.leap / 2.0;
        self.text.tall.map(|v| (v - half).max(0.0) * self.size)
    }

    // How far a line needs to be seen above and below its middle, at least `least` ems.
    pub fn reach(&self, least: f32) -> [f32; 2] {
        self.text.tall.map(|v| v.max(least) * self.size)
    }
}

#[cfg(test)]
#[path = "block_tests.rs"]
mod tests;
