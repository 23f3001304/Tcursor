use super::Live;
use crate::edit::art::num::{Num, ALONG, MAX_BEATS, NAMES};
use crate::export::looks::core::formula::{drawn, Formula, Table};
use std::sync::Arc;

// Which of the names is the place along something.
const U: usize = NAMES.len();

// All a formula knows: the usual names, the place along something, and the beats.
pub type Values = [f32; ALONG.len() + MAX_BEATS];

// A formula of a line or a text with all it knows but for the place, which goes from 0 to 1.
pub struct Along<'a> {
    f: Arc<Formula>,
    all: Values,
    n: usize,
    table: Table<'a>,
}

impl Along<'_> {
    pub fn at(&self, u: f32) -> f32 {
        let mut all = self.all;
        all[U] = u;
        self.f.reading(&all[..self.n], self.table)
    }
}

impl<'a> Live<'a> {
    // A formula that is worked out at many places along something.
    pub fn along_it(&self, formula: &str) -> Option<Along<'a>> {
        let names = || self.art.names(true).iter().map(|n| n.to_string()).collect();
        let f = drawn(formula, self.which | 1, names)?;
        let mut all = [0.0; ALONG.len() + MAX_BEATS];
        all[..NAMES.len()].copy_from_slice(&self.usual());
        all[ALONG.len()..].copy_from_slice(&self.beats);
        Some(Along {
            f,
            all,
            n: ALONG.len() + self.art.beats.len().min(MAX_BEATS),
            table: self.told(),
        })
    }

    // The same at a place along a line or a text, from 0 to 1.
    pub fn along(&self, n: &Num, u: f32) -> f32 {
        let Num::Says(f) = n else {
            return self.num(n);
        };
        self.along_it(f).map_or(0.0, |f| f.at(u))
    }
}
