use crate::edit::art::num::Key;
use crate::edit::art::part::moves::{How, Move};
use crate::edit::words::motion::Ease;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::free::act::ease::ease;

pub fn led(keys: &[Key], t: f32, len: f32) -> f32 {
    let at = |k: &Key| {
        if k.at.secs < 0.0 {
            len + k.at.secs
        } else {
            k.at.secs
        }
    };
    let Some(first) = keys.first() else {
        return 0.0;
    };
    let mut was = (at(first), first.to);
    if t <= was.0 {
        return was.1;
    }
    for k in &keys[1..] {
        let next = at(k).max(was.0);
        if t < next {
            return mix(was.1, k.to, ease(k.ease, (t - was.0) / (next - was.0)));
        }
        was = (next, k.to);
    }
    was.1
}

fn usual(how: How) -> Ease {
    match how {
        How::Fade | How::None | How::Type => Ease::Even,
        How::Draw | How::Wipe | How::Soft | How::Carry => Ease::Smooth,
        How::Pop => Ease::Over,
        _ => Ease::Out,
    }
}

// How far a part is in, with and without its ease. `late` is how much later than its neighbours it sets off.
pub fn coming(m: &Move, t: f32, late: f32) -> (f32, f32) {
    let q = ((t - m.at.secs - late) / m.secs.max(1e-3)).clamp(0.0, 1.0);
    (ease(m.ease.unwrap_or(usual(m.how)), q), q)
}

// The same for leaving: 1 while it is all there, 0 when it is gone.
pub fn leaving(m: &Move, left: f32, late: f32) -> f32 {
    let q = ((left - m.at.secs - late) / m.secs.max(1e-3)).clamp(0.0, 1.0);
    let way = match m.ease.unwrap_or(usual(m.how)) {
        // What came with a swing leaves without one.
        Ease::Over | Ease::Spring | Ease::Bounce => Ease::Out,
        e => e,
    };
    ease(way, q)
}
