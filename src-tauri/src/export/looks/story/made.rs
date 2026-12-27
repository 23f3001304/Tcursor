use super::gear::{look, Gear};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::made::MADE;

// A written effect tells its own story, in its formulas.
fn rest(_: &Now) -> State {
    State::default()
}

pub const LOOKS: &[Gear] = &[
    look("made-picture", rest).fx(MADE),
    look("made-window", rest).fx(MADE),
    look("made-cut", rest).fx(MADE),
    look("made-space", rest).mesh(MADE, |_| (6, 1)).loose(),
];
