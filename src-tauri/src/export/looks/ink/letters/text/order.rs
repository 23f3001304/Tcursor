use super::Text;
use std::ops::Range;

// Turns around whatever runs the other way, the deepest parts first: rule L2 of Unicode's bidirectional
// algorithm.
pub fn order(levels: &[u8]) -> Vec<usize> {
    let mut all: Vec<usize> = (0..levels.len()).collect();
    for level in (1..=levels.iter().copied().max().unwrap_or(0)).rev() {
        let mut from = 0;
        while from < all.len() {
            let deep = |i: &usize| levels[*i] >= level;
            let long = all[from..].iter().take_while(|i| deep(i)).count();
            all[from..from + long].reverse();
            from += long.max(1);
        }
    }
    all
}

impl Text {
    // Where the words of a line start when its left end is at `x`. The spaces between them take part in the
    // order as well.
    pub fn places(&self, on: Range<usize>, mut x: f32, size: f32) -> Vec<f32> {
        let words = &self.words[on];
        let mut out = vec![0.0; words.len()];
        let (mut levels, mut items) = (Vec::new(), Vec::new());
        for (i, w) in words.iter().enumerate() {
            if i > 0 {
                levels.push(w.air);
                items.push((i, false));
            }
            levels.push(w.level);
            items.push((i, true));
        }
        for (i, is_word) in order(&levels).into_iter().map(|i| items[i]) {
            if is_word {
                out[i] = x;
            }
            let step = if is_word { words[i].wide } else { words[i].gap };
            x += step * size;
        }
        out
    }

    // Whether these letters are read from the right.
    pub fn runs_back(&self, word: usize) -> bool {
        self.words[word].level % 2 == 1
    }

    // A word with everything that is tied to it: how far it goes and how wide it is.
    pub fn held(&self, word: usize) -> (usize, f32) {
        let more = self.words[word + 1..].iter().take_while(|w| w.tied).count();
        let to = word + 1 + more;
        (to, self.words[word..to].iter().map(|w| w.wide).sum())
    }

    // Which word this is for somebody who only counts what stands between spaces.
    pub fn turn(&self, word: usize) -> usize {
        self.words[1..=word].iter().filter(|w| !w.tied).count()
    }
}
