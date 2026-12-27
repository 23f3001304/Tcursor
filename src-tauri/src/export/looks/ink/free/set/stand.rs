use super::{Bit, Fit, Row, Set, Typed};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::letters::block::{Block, Spot};

impl Set {
    // Puts the letters of one typed line in their places, each line starting at x = 0.
    pub(super) fn stand(&mut self, t: Typed, f: Fit, y: &mut f32) {
        let first = self.blocks.len();
        let drop = |i: usize| {
            let p = &t.pieces[i];
            p.text.style.face().drop * p.k
        };
        // A line with nothing but marked words stands on their own ground.
        let base = match t.pieces.iter().position(|p| !p.accent) {
            Some(plain) => drop(plain),
            None if t.pieces.is_empty() => 0.0,
            None => drop(0),
        };
        let mut spots: Vec<Vec<Spot>> = t.pieces.iter().map(|_| Vec::new()).collect();
        let mut rows = Vec::new();
        for (on, wide) in &f.lines {
            let tall = t.tall(on.clone()) * f.size;
            let mid = *y + tall / 2.0;
            let row = self.rows.len() + rows.len();
            for (run, word, x) in t.places(on.clone()) {
                let p = &t.pieces[run];
                let (size, w) = (p.k * f.size, &p.text.words[word]);
                // Letters of all sizes stand on one ground.
                let y = mid + (base - drop(run)) * f.size;
                spots[run].extend(w.letters.clone().map(|letter| {
                    let l = &p.text.letters[letter];
                    Spot {
                        letter,
                        x: x * f.size + l.x * size,
                        y,
                        wide: (l.wide - p.text.style.track) * size,
                        word,
                        row,
                    }
                }));
            }
            let last = t.held[on.end - 1].run;
            let track = t.pieces[last].text.style.track * t.pieces[last].k;
            let end = (wide - track) * f.size;
            rows.push([0.0, mid - tall / 2.0, end, mid + tall / 2.0]);
            *y += tall;
        }
        let mut begun = self.words;
        let first_row = self.rows.len();
        self.rows
            .extend(rows.into_iter().map(|on| Row { on, bits: 0..0 }));
        for ((run, p), spots) in t.pieces.into_iter().enumerate().zip(spots) {
            let size = p.k * f.size;
            // A run right behind another one goes on with its last word.
            let begins = if run == 0 || p.gap {
                begun
            } else {
                begun.max(1) - 1
            };
            let block = Block {
                size,
                wide: 0.0,
                high: 0.0,
                lines: Vec::new(),
                spots,
                text: p.text,
            };
            let units = block.units();
            let many = units.len();
            for (i, on) in units.into_iter().enumerate() {
                let s = &block.spots[on.start];
                let [x0, x1] = block.span(on.clone());
                let signs = &block.text.signs[block.text.letters[s.letter].signs.clone()];
                let own = match signs {
                    [one] if on.len() == 1 && !one.glyph.cut.plain() => Some(one.glyph),
                    _ => None,
                };
                let word = begins + block.text.turn(s.word);
                begun = begun.max(word + 1);
                self.bits.push(Bit {
                    block: first + run,
                    mid: block.mid(&on),
                    wide: x1 - x0,
                    takes: x1 - x0,
                    aside: 0.0,
                    size,
                    word,
                    line: s.row,
                    accent: p.accent,
                    count: p.count.map(|c| (c, many - 1 - i)),
                    own,
                    on,
                });
            }
            self.blocks.push(block);
        }
        self.words = begun;
        for (i, row) in self.rows.iter_mut().enumerate().skip(first_row) {
            let of = |b: &Bit| b.line == i;
            let from = self.bits.iter().position(of).unwrap_or(0);
            let to = self.bits.iter().rposition(of).map_or(0, |v| v + 1);
            row.bits = from..to.max(from);
        }
    }

    // Moves every line to its side, with the middle of the widest one at 0.
    pub(super) fn align(&mut self, side: Side) {
        let wide = self.wide;
        let by = |r: &Row| match side {
            Side::Left => -wide / 2.0,
            Side::Middle => -r.on[2] / 2.0,
            Side::Right => wide / 2.0 - r.on[2],
        };
        let by: Vec<f32> = self.rows.iter().map(by).collect();
        for b in &mut self.bits {
            b.mid[0] += by[b.line];
            for s in &mut self.blocks[b.block].spots[b.on.clone()] {
                s.x += by[b.line];
            }
        }
        for (r, x) in self.rows.iter_mut().zip(by) {
            r.on[0] += x;
            r.on[2] += x;
        }
    }
}
