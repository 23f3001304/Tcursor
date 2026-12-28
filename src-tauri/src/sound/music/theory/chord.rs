// A chord in half tones above the ground note of the key: where it stands, what lies on it, and the note
// in the bass when that is another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    pub root: i32,
    pub over: Vec<i32>,
    pub bass: i32,
}

// What may stand behind the step of a chord, and the notes it means above its root.
const KINDS: [(&str, &[i32]); 19] = [
    ("", &[0, 4, 7]),
    ("m", &[0, 3, 7]),
    ("6", &[0, 4, 7, 9]),
    ("69", &[0, 4, 7, 9, 14]),
    ("add9", &[0, 4, 7, 14]),
    ("madd9", &[0, 3, 7, 14]),
    ("maj7", &[0, 4, 7, 11]),
    ("maj9", &[0, 4, 7, 11, 14]),
    ("m6", &[0, 3, 7, 9]),
    ("m7", &[0, 3, 7, 10]),
    ("m9", &[0, 3, 7, 10, 14]),
    ("m11", &[0, 3, 7, 10, 14, 17]),
    ("7", &[0, 4, 7, 10]),
    ("9", &[0, 4, 7, 10, 14]),
    ("13", &[0, 4, 10, 14, 21]),
    ("sus", &[0, 5, 7]),
    ("sus2", &[0, 2, 7]),
    ("7sus", &[0, 5, 7, 10]),
    ("9sus", &[0, 5, 7, 10, 14]),
];

const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

// "b6" is the sixth step, a half tone lower.
fn step(text: &str) -> Option<(i32, &str)> {
    let (by, text) = match text.strip_prefix('b') {
        Some(rest) => (-1, rest),
        None => (0, text),
    };
    let at = text.chars().next()?.to_digit(10)?;
    let half = STEPS.get((at as usize).checked_sub(1)?)?;
    Some((half + by, &text[1..]))
}

impl Chord {
    // Reads "4maj9", "b7add9" or "1/3": the step of the major scale, the kind, and a bass after a line.
    pub fn read(text: &str) -> Option<Self> {
        let (top, low) = match text.split_once('/') {
            Some((a, b)) => (a, Some(b)),
            None => (text, None),
        };
        let (root, kind) = step(top)?;
        let over = KINDS.iter().find(|k| k.0 == kind)?.1.to_vec();
        let bass = match low {
            Some(b) => step(b)?.0,
            None => root,
        };
        Some(Self { root, over, bass })
    }

    // Its notes from 0 to 11 above the ground note, the most telling ones first: third and seventh, then what
    // colours it, then the fifth, and the root last, because the bass plays it.
    pub fn telling(&self) -> Vec<i32> {
        let rank = |i: i32| match i {
            2..=5 => 0,
            9..=11 => 1,
            13..=21 => 2,
            6..=8 => 3,
            _ => 4,
        };
        let mut all = self.over.clone();
        all.sort_by_key(|i| rank(*i));
        all.iter().map(|i| (self.root + i).rem_euclid(12)).collect()
    }

    pub fn has(&self, note: i32) -> bool {
        self.over
            .iter()
            .any(|i| (self.root + i - note).rem_euclid(12) == 0)
    }
}

// A row of chords, one after the other.
pub fn row(text: &str) -> Vec<Chord> {
    text.split_whitespace().filter_map(Chord::read).collect()
}
