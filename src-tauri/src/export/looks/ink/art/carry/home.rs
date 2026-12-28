use super::carried;
use crate::edit::art::part::film::{film, Film};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::moves::Move;
use crate::edit::art::part::Part;
use crate::edit::art::Art;

// In the first half of the way back into the window everything else leaves.
const GONE: f32 = 0.5;

// How long before the end of a drawing everything has left but what turns into the window again. None when nothing does.
pub fn goes_home(art: &Art) -> Option<f32> {
    let all = art.all().into_iter().filter_map(back);
    let gone = all.map(|m| m.at.secs + m.secs * (1.0 - GONE));
    gone.reduce(f32::max)
}

// The way of a part back into the window.
fn back(p: &Part) -> Option<&Move> {
    carried(&p.go).filter(|m| film(&m.part) == Some(Film::Screen))
}

// Whether something in a group turns into the window again and the group itself does not.
pub fn sends_home(p: &Part) -> bool {
    let sends = |q: &Part| back(q).is_some() || sends_home(q);
    p.kind == Kind::Group && back(p).is_none() && p.parts.iter().any(sends)
}
