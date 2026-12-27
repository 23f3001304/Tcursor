use crate::export::looks::core::space::P2;
use crate::export::looks::plan::told::Told;

const GAP: f32 = 64.0;

// A part of the window that has risen as a card: where it came from, where it goes, how large it is
// and how far up.
#[derive(Clone, Copy)]
struct Card {
    from: f32,
    to: P2,
    half: P2,
    up: f32,
}

fn card(t: &Told) -> Option<Card> {
    let s = &t.state;
    // A card with a beam stays above the place it came from.
    let pose = s.card.filter(|_| s.hits.is_none())?;
    let ([x, _], to) = pose.at.zip(pose.to)?;
    let [x0, y0, x1, y1] = s.rect;
    Some(Card {
        from: x,
        to,
        half: [(x1 - x0) / 2.0 * pose.grow, (y1 - y0) / 2.0 * pose.grow],
        up: s.lift,
    })
}

// How far `a` makes way for `b`, to the side it came from. `first`: it wins when both came from one place.
fn way(a: Card, b: Card, first: bool) -> f32 {
    let side = match a.from == b.from {
        true if first => -1.0,
        true => 1.0,
        false => (a.from - b.from).signum(),
    };
    let short = a.half[0] + b.half[0] + GAP - side * (a.to[0] - b.to[0]);
    let level = a.half[1] + b.half[1] - (a.to[1] - b.to[1]).abs();
    let level = (level / a.half[1].min(b.half[1]).max(1.0)).clamp(0.0, 1.0);
    side * short.max(0.0) / 2.0 * level * a.up.min(b.up)
}

// Cards that rise to one place stand next to each other there, as far as both are up. So one that comes
// or goes pushes the others aside and lets them back without a jump.
pub fn apart(told: &mut [Told], wide: f32) {
    let cards: Vec<Option<Card>> = told.iter().map(card).collect();
    for (i, t) in told.iter_mut().enumerate() {
        let Some(a) = cards[i] else { continue };
        let others = cards.iter().enumerate().filter(|(j, _)| *j != i);
        let ways = others.filter_map(|(j, b)| Some(way(a, (*b)?, i < j)));
        let x = a.to[0] + ways.sum::<f32>();
        let (lo, hi) = (a.half[0], wide - a.half[0]);
        let x = x.clamp(a.to[0].min(lo), a.to[0].max(hi));
        if let Some(pose) = t.state.card.as_mut() {
            pose.to = Some([x, a.to[1]]);
        }
    }
}

#[cfg(test)]
#[path = "apart_tests.rs"]
mod tests;
