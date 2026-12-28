use crate::edit::art::part::film::{film, Film, SIGN};
use crate::edit::art::part::moves::How;
use crate::edit::art::part::Part;
use crate::edit::art::Art;

pub fn all_of_it(art: &Art) -> Result<(), String> {
    let mut whole = [&art.come, &art.go].into_iter().flatten();
    match whole.any(|m| m.how == How::Carry) {
        true => Err("\"carry\" is for single parts: give it to the one that goes on".into()),
        false => Ok(()),
    }
}

// What a part goes on from. The drawing before is not known here; whether that one has such a part is a matter of
// the film.
pub fn ways(p: &Part) -> Result<(), String> {
    for (key, m) in [("come", &p.come), ("go", &p.go)] {
        let Some(m) = m else { continue };
        let at = |say: &str| Err(format!("\"{}.{key}\": {say}", p.id));
        let window = film(&m.part) == Some(Film::Screen);
        if m.how != How::Carry {
            if m.part.is_empty() {
                continue;
            }
            return at("\"part\" belongs to \"how\": \"carry\"");
        }
        if key == "go" && !window {
            return at("a part can leave with \"carry\" only into the recording: \"part\": \"@screen\". When the next graphic goes on with it, it needs no \"go\": that one has \"come\": {\"how\": \"carry\"}");
        }
        if m.part.starts_with(SIGN) && !window {
            return at("\"part\" is the id of a part of the graphic before, or \"@screen\"");
        }
    }
    Ok(())
}
