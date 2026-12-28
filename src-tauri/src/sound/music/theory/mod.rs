pub mod chord;
pub mod tune;
pub mod voicing;

// Half tones of the seven steps above the ground note.
pub const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
pub const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];

// Where a piece is at home: its ground note from 0 (C) to 11 (B), and whether it is a minor one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub root: i32,
    pub minor: bool,
}

const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

impl Key {
    // Reads "D", "F# minor", "Bbm" or "c major".
    pub fn read(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut letters = text.chars();
        let first = letters.next()?.to_ascii_uppercase();
        let at = NAMES.iter().position(|n| *n == first.to_string())? as i32;
        let rest = letters.as_str();
        let (by, rest) = match rest.chars().next() {
            Some('#') => (1, &rest[1..]),
            Some('b') => (-1, &rest[1..]),
            _ => (0, rest),
        };
        let minor = match rest.trim().to_ascii_lowercase().as_str() {
            "m" | "min" | "minor" => true,
            "" | "maj" | "major" => false,
            _ => return None,
        };
        Some(Self {
            root: (at + by).rem_euclid(12),
            minor,
        })
    }

    pub fn name(&self) -> String {
        let end = if self.minor { " minor" } else { " major" };
        format!("{}{end}", NAMES[self.root.rem_euclid(12) as usize])
    }

    pub fn steps(&self) -> [i32; 7] {
        if self.minor {
            MINOR
        } else {
            MAJOR
        }
    }

    // The nearest note of the scale at or below `note`.
    pub fn down_to(&self, note: i32) -> i32 {
        let has = |n: i32| self.steps().contains(&(n - self.root).rem_euclid(12));
        (0..12).map(|d| note - d).find(|n| has(*n)).unwrap_or(note)
    }

    // `by` steps of the scale above a note that lies in it.
    pub fn step(&self, note: i32, by: i32) -> i32 {
        let steps = self.steps();
        let from = note - self.root;
        let at = steps
            .iter()
            .position(|s| *s == from.rem_euclid(12))
            .unwrap_or(0) as i32;
        let to = at + by;
        self.root
            + from.div_euclid(12) * 12
            + to.div_euclid(7) * 12
            + steps[to.rem_euclid(7) as usize]
    }
}

#[cfg(test)]
#[path = "theory_tests.rs"]
mod tests;
