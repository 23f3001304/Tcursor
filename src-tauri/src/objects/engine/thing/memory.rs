// What the model remembers of the pictures it has seen, and the order it wants it in.
use super::{tensor, FIELDS};
use crate::objects::engine::ort::Tensor;
use std::collections::VecDeque;

const WIDE: usize = 64;
const DEEP: usize = 256;
// How many pictures it looks back at, the one that was pointed at included, and how many short notes of them.
pub const BACK: usize = 7;
const NOTES: usize = 16;

pub struct Kept {
    pub fields: Vec<f32>,
    pub place: Vec<f32>,
    pub note: Vec<f32>,
}

// For each step back a row of numbers that says how long ago it was.
pub struct Ages(Vec<Vec<f32>>);

impl Ages {
    pub fn new(all: Vec<Vec<f32>>) -> Option<Ages> {
        let fits = all.len() == BACK && all.iter().all(|a| a.len() == WIDE);
        fits.then_some(Ages(all))
    }
}

#[derive(Default)]
pub struct Memory {
    first: Option<Kept>,
    // The newest first.
    last: VecDeque<Kept>,
    since: usize,
}

// Which of `have` pictures stand at the places of the memory, the newest first. With too few of them the oldest
// stands in for the rest.
pub fn back(have: usize, places: usize) -> impl Iterator<Item = usize> {
    (0..places).map(move |i| i.min(have.saturating_sub(1)))
}

impl Memory {
    pub fn is_empty(&self) -> bool {
        self.first.is_none()
    }

    pub fn begin(&mut self, k: Kept) {
        *self = Memory {
            first: Some(k),
            ..Memory::default()
        };
    }

    pub fn add(&mut self, k: Kept) {
        self.since += 1;
        self.last.push_front(k);
        self.last.truncate(NOTES - 1);
    }

    // Everything it knows, and what says when it was. `aged` turns times ago, as shares of the longest one, into rows
    // of numbers.
    pub fn told(
        &self,
        ages: &Ages,
        aged: impl FnOnce(&Tensor) -> Result<Tensor, String>,
    ) -> Result<[Tensor; 2], String> {
        let first = self.first.as_ref().ok_or("Nothing was pointed at.")?;
        let last = |i: usize| self.last.get(i).unwrap_or(first);
        let age = |i: usize| match self.last.is_empty() {
            true => BACK - 1,
            false => i,
        };
        let recent = back(self.last.len(), BACK - 1).map(|i| (last(i), age(i)));
        let (mut memory, mut places) = (Vec::new(), Vec::new());
        for (kept, age) in [(first, BACK - 1)].into_iter().chain(recent) {
            memory.extend_from_slice(&kept.fields);
            let rows = kept.place.chunks_exact(WIDE);
            places.extend(rows.flat_map(|r| r.iter().zip(&ages.0[age]).map(|(a, b)| a + b)));
        }
        // It is the one before the one that is looked at now.
        let since = (self.since + 1) as f32;
        let mut ago = vec![since];
        memory.extend_from_slice(&first.note);
        for i in back(self.last.len(), NOTES - 1) {
            memory.extend_from_slice(&last(i).note);
            ago.push(match self.last.is_empty() {
                true => since,
                false => (i + 1) as f32,
            });
        }
        let most = (NOTES - 1) as f32;
        let ago = ago.iter().map(|v| v / most).collect();
        let ages = aged(&tensor(&[NOTES as i64], ago))?;
        // A note is as long as four fields.
        for row in ages.data.chunks_exact(WIDE) {
            (0..DEEP / WIDE).for_each(|_| places.extend_from_slice(row));
        }
        let long = [(memory.len() / WIDE) as i64, 1, WIDE as i64];
        debug_assert_eq!(memory.len(), (BACK * FIELDS + NOTES * DEEP / WIDE) * WIDE);
        Ok([tensor(&long, memory), tensor(&long, places)])
    }
}
