use super::{Piece, Style, Text};
use crate::export::looks::ink::atlas::draw::outline::{drawn, touch};
use crate::export::looks::ink::letters::fonts::made::{joined, picture, Part};
use crate::export::looks::ink::letters::fonts::Glyph;
use crate::export::looks::ink::letters::shape::{Bit, Flow};
use std::ops::Range;
use std::sync::{Arc, Mutex};

// How many texts are remembered. A frame of the spoken words asks for less than half of them.
const KEPT: usize = 256;
// A joined word wider than this is drawn letter by letter: it would not fit into the atlas.
const WIDEST: f32 = 13.0;
const EM: f32 = 128.0;

type Known = (Style, String, Arc<Text>);

// INVARIANT: every look sets its words again in every frame. Letters are shaped once and then remembered.
pub fn known(style: Style, words: &str) -> Text {
    static KNOWN: Mutex<Vec<Known>> = Mutex::new(Vec::new());
    let lock = || KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let same = |k: &Known| k.0 == style && k.1 == words;
    let mut all = lock();
    if let Some(i) = all.iter().rposition(same) {
        let last = all.len() - 1;
        all.swap(i, last);
        return all[last].2.as_ref().clone();
    }
    drop(all);
    let made = Arc::new(shaped(style, words));
    let mut all = lock();
    if all.len() >= KEPT {
        all.drain(..KEPT / 2);
    }
    all.push((style, words.into(), made.clone()));
    made.as_ref().clone()
}

fn shaped(style: Style, words: &str) -> Text {
    let face = style.face();
    let flow = Flow::new(face, words);
    let mut t = Text::blank(style);
    t.back = flow.back;
    let space = face.glyph(' ').map_or(0.25, |g| g.wide) + style.track;
    for run in flow.runs {
        let from = t.words.len();
        let mut add = super::Add {
            gap: if run.air.is_some() { space } else { 0.0 },
            level: run.level,
            air: run.air.unwrap_or(run.level),
            tied: run.tied,
            ..Default::default()
        };
        for bit in run.bits {
            match bit {
                Bit::Sign(c) => t.add(c, &mut add),
                Bit::Letter {
                    parts,
                    wide,
                    strung,
                    coloured,
                } => {
                    let glyph = if coloured { picture } else { joined }(&parts, wide);
                    t.set(glyph, wide, strung, &mut add);
                }
            }
        }
        for word in from..t.words.len() {
            if run.level % 2 == 1 {
                t.mirror(word);
            }
            t.hang(word);
        }
    }
    t.measure();
    t
}

impl Text {
    fn set(&mut self, glyph: Glyph, wide: f32, strung: bool, add: &mut super::Add) {
        let track = self.style.track;
        let x = self.open(add).wide;
        let x = if add.strung { x - track } else { x };
        self.stand(glyph, x, wide + track);
        (add.was, add.bound, add.strung) = (None, false, strung);
        if let Some(word) = self.words.last_mut() {
            word.strung |= strung;
        }
    }

    // The letters of a word that runs to the left: the first one stands at its right end.
    fn mirror(&mut self, word: usize) {
        let w = &self.words[word];
        for l in &mut self.letters[w.letters.clone()] {
            l.x = w.wide - l.x - l.wide;
        }
    }

    // Finds the letters that touch each other. They become one piece with one outline around it.
    fn hang(&mut self, word: usize) {
        let all = self.words[word].letters.clone();
        let mut from = all.start;
        for to in all.start + 1..=all.end {
            if to < all.end && self.hangs(to) {
                continue;
            }
            if to - from > 1 {
                self.piece(from..to);
            }
            from = to;
        }
    }

    fn parts(&self, letter: usize) -> impl Iterator<Item = Part> + '_ {
        let l = &self.letters[letter];
        let signs = self.signs[l.signs.clone()].iter();
        signs.flat_map(move |s| {
            let x = l.x + s.x;
            let parts = s.glyph.parts();
            (0..parts.len()).map(move |i| parts[i].right(x))
        })
    }

    fn hangs(&self, letter: usize) -> bool {
        let shaped = |i: usize| {
            let signs = &self.signs[self.letters[i].signs.clone()];
            signs.iter().all(|s| s.glyph.made() && !s.glyph.coloured())
        };
        let (a, b) = (letter - 1, letter);
        if !shaped(a) || !shaped(b) {
            return false;
        }
        let [a, b] = [a, b].map(|i| {
            let parts: Vec<Part> = self.parts(i).collect();
            drawn(&parts, EM)
        });
        touch(&a, &b)
    }

    fn piece(&mut self, letters: Range<usize>) {
        let x0 = self.letters[letters.start].x;
        let parts = letters.clone().flat_map(|i| self.parts(i));
        let parts: Vec<Part> = parts.map(|p| p.right(-x0)).collect();
        let glyph = joined(&parts, self.letters[letters.start].wide);
        if glyph.ink[2] - glyph.ink[0] > WIDEST {
            return;
        }
        for l in &mut self.letters[letters.clone()] {
            l.piece = Some(self.pieces.len());
        }
        self.pieces.push(Piece { letters, glyph });
    }

    // Marks above and below the letters need more room than Latin has between its lines, and a little air.
    fn measure(&mut self) {
        let drop = self.style.face().drop;
        let made = self.signs.iter().filter(|s| s.glyph.made());
        let ink = made.map(|s| [-s.glyph.ink[1] - drop, s.glyph.ink[3] + drop]);
        self.tall = ink.fold([0.0; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
        let leap = self.tall[0] + self.tall[1] + 0.06;
        self.style.leap = self.style.leap.max(leap.min(1.9));
    }
}
