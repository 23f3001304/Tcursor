use super::chord::Chord;

// Where a group of voices sings: how many there are, the lowest and the highest note, and the middle it
// likes to stay near.
#[derive(Clone, Copy, Debug)]
pub struct Choir {
    pub voices: usize,
    pub low: i32,
    pub high: i32,
}

// Two notes closer than this sound muddy when the lower one lies below the note named with it.
const CLOSE: [(i32, i32); 3] = [(3, 53), (4, 48), (7, 41)];

fn muddy(v: &[i32]) -> i32 {
    v.windows(2)
        .map(|w| {
            let apart = w[1] - w[0];
            let bad = CLOSE
                .iter()
                .any(|(least, under)| apart < *least && w[0] < *under);
            (bad as i32) * 40 + ((apart > 12) as i32) * 12 + ((apart == 1) as i32) * 7
        })
        .sum()
}

// How far the voices have to go. Large leaps cost more than several small steps, and the top voice, which the
// ear follows, costs most. Fifths and octaves that move together in the outer voices sound empty.
fn way(from: &[i32], to: &[i32]) -> i32 {
    let last = from.len() - 1;
    let each: i32 = from
        .iter()
        .zip(to)
        .enumerate()
        .map(|(i, (a, b))| {
            let d = (a - b).abs();
            d + (d > 4) as i32 * d * 2 + (i == last && d > 2) as i32 * (d - 2) * 3
        })
        .sum();
    let outer = |v: &[i32]| (v[last] - v[0]).rem_euclid(12);
    let same = outer(from) == outer(to) && [0, 7].contains(&outer(to)) && from[last] != to[last];
    each + same as i32 * 6
}

impl Choir {
    fn middle(&self) -> i32 {
        (self.low + self.high) / 2
    }

    fn all(&self, notes: &[i32], root: i32) -> Vec<Vec<i32>> {
        let mut out: Vec<Vec<i32>> = vec![vec![]];
        for n in notes {
            let first = self.low + (root + n - self.low).rem_euclid(12);
            let places: Vec<i32> = (first..=self.high).step_by(12).collect();
            out = out
                .into_iter()
                .flat_map(|v| {
                    places.iter().map(move |p| {
                        let mut v = v.clone();
                        v.push(*p);
                        v
                    })
                })
                .collect();
        }
        for v in &mut out {
            v.sort_unstable();
            v.dedup();
        }
        out.retain(|v| v.len() == notes.len());
        out
    }

    // The notes of a chord, low to high, as near as possible to the ones that sound now.
    pub fn sing(&self, chord: &Chord, root: i32, now: Option<&[i32]>) -> Vec<i32> {
        let mut notes = chord.telling();
        notes.truncate(self.voices);
        // A chord with fewer notes than voices sings some of them twice, the root first.
        let own = notes.clone();
        for n in own.iter().rev().cycle().take(self.voices - notes.len()) {
            notes.push(*n);
        }
        let mut all = self.all(&notes, root);
        if all.is_empty() {
            all = self.all(&own, root);
        }
        let cost = |v: &Vec<i32>| {
            let mean = v.iter().sum::<i32>() / v.len() as i32;
            let off = (mean - self.middle()).abs();
            let go = now
                .filter(|n| n.len() == v.len())
                .map_or(0, |n| way(n, v) * 3);
            go + off * if now.is_some() { 1 } else { 4 } + muddy(v)
        };
        all.into_iter().min_by_key(cost).unwrap_or_default()
    }

    pub fn through(&self, chords: &[Chord], root: i32) -> Vec<Vec<i32>> {
        let mut out: Vec<Vec<i32>> = Vec::with_capacity(chords.len());
        for c in chords {
            let next = self.sing(c, root, out.last().map(Vec::as_slice));
            out.push(next);
        }
        out
    }
}
