use super::Text;

// The least space between two words, in ems, when their font has that much.
const AIR: f32 = 0.22;
// And between the ink of two letters: with less an r and an n read as an m.
const SLIT: f32 = 0.028;
// The heaviest letters stand so close in their font that a foot meets the next one: that is no reaching over.
const MEET: f32 = 0.012;

// Letters set close must not pull their words together: these stay as far apart as their font has them, or this.
pub fn aired(gap: f32, track: f32) -> f32 {
    if track >= 0.0 || gap <= 0.0 {
        return gap;
    }
    gap.max((gap - track).min(AIR) - track)
}

impl Text {
    pub fn air(&mut self) {
        let track = self.style.track;
        if track >= 0.0 {
            return;
        }
        for i in 0..self.words.len() {
            self.words[i].gap = aired(self.words[i].gap, track);
            // Letters that join, and words that run to the left, stand as their script wants it.
            if !self.words[i].strung && self.words[i].level % 2 == 0 {
                self.words[i].wide += self.part(i, track);
            }
        }
    }

    // Letters that would touch move apart. Pairs that reach over each other in their font still do.
    fn part(&mut self, word: usize, track: f32) -> f32 {
        let (mut moved, mut end): (f32, Option<f32>) = (0.0, None);
        for l in &mut self.letters[self.words[word].letters.clone()] {
            let ink = self.signs[l.signs.start].glyph.ink;
            if let Some(end) = end {
                let slit = l.x + ink[0] - end;
                if slit - track >= -MEET {
                    moved += (SLIT - slit).max(0.0);
                }
            }
            end = Some(l.x + ink[2]);
            l.x += moved;
        }
        moved
    }
}
