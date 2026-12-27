mod air;
mod stuff;

use crate::edit::words::own::Stuff;
use crate::edit::words::Words;
use crate::export::looks::ink::pen::own::Own;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const KEPT: usize = 64;

// The texture of the accent, or nothing when it has the same one as the other words.
fn accent(w: &Words) -> Option<&Stuff> {
    w.accent.stuff.as_ref()
}

// Which of the textures the letters have, as `ink-own.wgsl` counts them: 0 is none.
pub fn which(w: &Words, is_accent: bool) -> f32 {
    match accent(w).filter(|_| is_accent) {
        Some(s) if s.plain() => 0.0,
        Some(_) => 2.0,
        None if w.ink.stuff.plain() => 0.0,
        None => 1.0,
    }
}

pub fn stuff_of(w: &Words, is_accent: bool) -> &Stuff {
    accent(w).filter(|_| is_accent).unwrap_or(&w.ink.stuff)
}

fn key(w: &Words) -> String {
    let mut out = String::new();
    for s in [Some(&w.ink.stuff), accent(w)] {
        let Some(s) = s.filter(|s| !s.plain()) else {
            out.push('-');
            continue;
        };
        s.formulas()
            .iter()
            .for_each(|f| out += &format!("{}|", f.1));
        out += &format!("{:?}", [s.scale, s.speed, s.bevel, s.gloss, s.metal]);
    }
    let a = &w.air;
    // What is drawn around the letters takes their colours when it has none, and colours are part of the code.
    let tones = if a.tones.is_empty() {
        &w.ink.tones
    } else {
        &a.tones
    };
    out + &format!(
        "{}|{}|{}|{}|{:?}{:?}",
        w.warp.x, w.warp.y, a.tone, a.much, a.light, a.front
    ) + &tones.join(",")
}

// The shader code for the formulas of a text, or nothing when it has none. Made once for each text.
pub fn own(w: &Words) -> Option<Arc<Own>> {
    static KNOWN: Mutex<Option<HashMap<String, Option<Arc<Own>>>>> = Mutex::new(None);
    let key = key(w);
    let mut lock = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let all = lock.get_or_insert_with(HashMap::new);
    if let Some(known) = all.get(&key) {
        return known.clone();
    }
    if all.len() >= KEPT {
        all.clear();
    }
    let (ink, fx) = (
        stuff::code([&w.ink.stuff, accent(w).unwrap_or(&w.ink.stuff)]),
        air::code(w),
    );
    let made = (ink.is_some() || fx.is_some()).then(|| {
        Arc::new(Own {
            key: key.clone(),
            ink,
            fx,
        })
    });
    all.insert(key, made.clone());
    made
}

#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
