use super::assets::{said, seen};
use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{may, must, Kind};
use crate::ai::director::ops::read::Args;
use crate::make::setup::Bench;
use crate::make::watch::Watch;
use crate::make::{self, job, Ask, What};
use crate::platform::secrets;
use crate::shelf;

// The most of one run. Each takes time, and at a service it costs the user money.
const MOST: usize = 12;
const MOST_WORDS: usize = make::MOST_WORDS;
const SEED: Kind = Kind::Count(i32::MAX as u32);
const SEED_SAY: &str = "Leave it out. The number of an earlier one makes that one again.";

pub const MAKE_PICTURE: Tool = Tool {
    name: "make_picture",
    title: "Making a picture",
    say: "Paints a new picture with an image model and puts it on the shelf of the user, where a graphic can use it by its id like any asset. Read how_to with assets first. It takes from seconds to some minutes. It works only when the user has set it up, and says so when not.",
    timed: false,
    fields: &[
        must("say", Kind::Words(MOST_WORDS), "What it shows, in plain words: the thing, its material, colours, light and view. No size, no background and no words to be written in it."),
        must("kind", Kind::Pick(&["object", "character", "scene", "texture", "photo"]), "object: one thing, cut out. character: somebody, cut out, who can come again. scene: a place or a mood to the edges. texture: a surface without a seam. photo: a photograph to the edges."),
        may("like", Kind::Ids, "Up to 3 ids of assets whose look it takes on. For a character: the id of the first picture of the same one."),
        may("shape", Kind::Pick(&["wide", "square", "tall"]), "Without it: wide for scene and photo, tall for character, square for the others."),
        may("seed", SEED, SEED_SAY),
    ],
    run: |w, a| made(w, a, What::Picture),
};

pub const MAKE_MODEL: Tool = Tool {
    name: "make_model",
    title: "Making a 3D model",
    say: "Makes a 3D model of one thing and puts it on the shelf, for a stage in a graphic. It is an experiment and takes minutes, so make one only when the thing has to turn or stand in a room; otherwise make a picture. Read how_to with assets first. It works only when the user has switched it on.",
    timed: false,
    fields: &[
        must("say", Kind::Words(MOST_WORDS), "The thing in plain words: its shape, material and colours."),
        may("like", Kind::Ids, "The id of one picture of that thing, cut out. The model is made from it. Without it a picture is made first."),
        may("seed", SEED, SEED_SAY),
    ],
    run: |w, a| made(w, a, What::Model),
};

// What the making of assets needs in a run. Without a bench there is none, as in most tests.
#[derive(Default)]
pub struct Making {
    pub bench: Option<Bench>,
    pub watch: Watch,
    pub count: usize,
    // Paragraphs that were spoken.
    pub said: usize,
}

fn size(shape: Option<String>) -> [u32; 2] {
    match shape.as_deref() {
        Some("wide") => [1536, 864],
        Some("tall") => [832, 1216],
        Some("square") => [1024, 1024],
        _ => [0, 0],
    }
}

// INVARIANT: this never fetches anything and never sets anything up. It only says what is missing.
fn made(w: &mut Workspace, a: &Args, what: What) -> Result<Reply, String> {
    let not = |why: String| {
        format!("{why} Only the user can do that, and it is up to them. Draw what you need as a graphic, or say in finish which picture would help.")
    };
    let making = &mut w.making;
    let bench = making.bench.clone();
    let bench = bench.ok_or_else(|| not("Making pictures is not possible here.".into()))?;
    let secrets = secrets();
    job::ready(&bench, secrets.as_ref(), what).map_err(not)?;
    if making.count == MOST {
        return Err(format!(
            "That were {MOST} already. Work with what is there."
        ));
    }
    let ask = Ask {
        what,
        say: a.text("say").unwrap_or_default(),
        kind: a.get("kind").unwrap_or_default(),
        like: a.get("like").unwrap_or_default(),
        size: size(a.text("shape")),
        seed: a.get("seed"),
    };
    let one = job::make(&bench, secrets.as_ref(), ask, &making.watch)?;
    making.count += 1;
    let mut reply = Reply::text(format!("It is on the shelf as {}", said(&one)));
    let picture = shelf::image(&one.id, 0.0).and_then(|(_, i)| seen(&i));
    reply.pictures.extend(picture);
    Ok(reply)
}

#[cfg(test)]
#[path = "making_tests.rs"]
mod tests;
