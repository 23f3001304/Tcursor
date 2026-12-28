use crate::make::{Ask, Kind, What};

// What goes before their words when there is something to look at.
fn lead(ask: &Ask) -> &'static str {
    match (ask.like.is_empty(), ask.kind, ask.like.len()) {
        (true, Kind::Photo, _) => "A photograph: ",
        (true, ..) => "",
        (_, Kind::Character, _) => "The same character as in the reference picture, with the same face, hair, body, clothes and colours, drawn in the same way: ",
        (_, _, 1) => "In the look of the reference picture, with the same material, light and colours: ",
        _ => "In the look of the reference pictures, with the same material, light and colours: ",
    }
}

fn tail(kind: Kind) -> &'static str {
    match kind {
        Kind::Object => "One single object, complete, nothing cut off, with room around it.",
        Kind::Character => {
            "One character, complete from head to feet, nothing cut off, with room around."
        }
        Kind::Scene => "It fills the whole picture to its edges. Nothing is written in it.",
        Kind::Texture => "A surface seen straight from above, the same all over, in even light. It fills the whole picture and repeats without a seam.",
        Kind::Photo => "Natural light, real materials. It fills the whole picture. Nothing is written in it.",
    }
}

const PLAIN: &str =
    "Soft even light. It stands alone on a plain, even, light grey background without a shadow.";
const CLEAR: &str = "Soft even light. Nothing else is in the picture.";
const ROUND: &str = "Seen a little from above and from the side, all of it sharp.";

// Their words with a few of ours around them. `clear` is for an engine that leaves the ground out by itself.
pub fn whole(ask: &Ask, clear: bool) -> String {
    let own = ask.say.trim_end_matches(['.', ' ']);
    let mut out = format!("{}{own}. {}", lead(ask), tail(ask.kind));
    if ask.kind.alone() {
        out += &format!(" {}", if clear { CLEAR } else { PLAIN });
    }
    if ask.what == What::Model {
        out += &format!(" {ROUND}");
    }
    out
}
