use crate::edit::art::GRAPHIC;
use crate::edit::look::{Look, LookValue};
use crate::edit::made::is_made;
use crate::edit::words::{Words, FREE_TEXT};
use crate::export::looks::catalog::entry;

// The knobs of a written effect are settings too, each with bounds of its own.
pub fn knob(k: &Look, key: &str, v: &LookValue) -> bool {
    let knobs = k.made.iter().flat_map(|m| &m.knobs);
    matches!(v, LookValue::Amount(a) if a.is_finite()) && knobs.into_iter().any(|n| n.key == key)
}

pub fn keep_known(k: &mut Look) {
    let Some(e) = entry(&k.look) else { return };
    let mut set = std::mem::take(&mut k.set);
    set.retain(|key, v| e.set.iter().any(|s| s.key == *key && s.takes(v)) || knob(k, key, v));
    k.set = set;
}

// What it says goes along when a text becomes another kind of text.
pub fn turn_into(k: &mut Look, key: String) {
    let said = match (&k.words, k.set.get("text")) {
        (Some(w), _) => Some(w.text.clone()),
        (None, Some(LookValue::Word(w))) => Some(w.clone()),
        _ => None,
    };
    k.look = key;
    let free = k.look == FREE_TEXT;
    if let Some(text) = said.filter(|t| !t.is_empty()) {
        if !free {
            k.set.insert("text".into(), LookValue::Word(text));
        } else if k.words.is_none() {
            k.words = Some(Box::new(Words {
                text,
                ..Words::default()
            }));
        }
    }
    k.words = k.words.take().filter(|_| free);
    k.made = k.made.take().filter(|_| free || is_made(&k.look));
    k.art = k.art.take().filter(|_| k.look == GRAPHIC);
    keep_known(k);
}
