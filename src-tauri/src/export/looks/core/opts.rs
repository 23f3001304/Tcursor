use crate::edit::look::LookValue;
use crate::export::looks::catalog::{Entry, Kind, Setting};
use std::collections::BTreeMap;

// The settings of one look: what the user chose, and the catalogue's value for the rest.
#[derive(Clone, Copy)]
pub struct Opts<'a> {
    pub entry: &'a Entry,
    pub set: &'a BTreeMap<String, LookValue>,
}

pub fn rgb(hex: &str) -> Option<[f32; 3]> {
    let h = hex
        .strip_prefix('#')
        .filter(|h| h.len() == 6 && h.is_ascii())?;
    let part = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?].map(|v| v as f32 / 255.0))
}

impl<'a> Opts<'a> {
    pub fn new(entry: &'a Entry, set: &'a BTreeMap<String, LookValue>) -> Opts<'a> {
        Opts { entry, set }
    }

    fn setting(&self, key: &str) -> Option<&'a Setting> {
        self.entry.set.iter().find(|s| s.key == key)
    }

    fn value(&self, s: &'a Setting) -> &'a LookValue {
        self.set
            .get(&s.key)
            .filter(|v| s.takes(v))
            .unwrap_or(&s.first)
    }

    pub fn has(&self, key: &str) -> bool {
        self.setting(key).is_some()
    }

    pub fn pick(&self, key: &str) -> usize {
        self.setting(key).map_or(0, |s| self.pick_of(s))
    }

    fn pick_of(&self, s: &'a Setting) -> usize {
        match self.value(s) {
            LookValue::Word(w) => s.choices.iter().position(|c| c.key == *w).unwrap_or(0),
            LookValue::Amount(_) => 0,
        }
    }

    pub fn is(&self, key: &str, choice: &str) -> bool {
        self.setting(key)
            .is_some_and(|s| matches!(self.value(s), LookValue::Word(w) if w == choice))
    }

    pub fn amount(&self, key: &str) -> f32 {
        match self.setting(key).map(|s| self.value(s)) {
            Some(LookValue::Amount(v)) => *v,
            _ => 0.5,
        }
    }

    pub fn words(&self, key: &str) -> &'a str {
        match self.setting(key).map(|s| self.value(s)) {
            Some(LookValue::Word(w)) => w,
            _ => "",
        }
    }

    pub fn colour(&self, key: &str) -> Option<[f32; 3]> {
        rgb(self.words(key))
    }

    // The numbers a shader reads as opt(0), opt(1), ...: picks and amounts, in catalogue order.
    pub fn numbers(&self) -> [f32; 8] {
        let mut out = [0.0; 8];
        let all = self.entry.set.iter().filter_map(|s| match s.kind {
            Kind::Pick => {
                let i = self.pick_of(s);
                Some(s.to.get(i).copied().unwrap_or(i as f32))
            }
            Kind::Amount => Some(self.amount(&s.key)),
            Kind::Colour | Kind::Words => None,
        });
        for (o, v) in out.iter_mut().zip(all) {
            *o = v;
        }
        out
    }
}

#[cfg(test)]
#[path = "opts_tests.rs"]
mod tests;
