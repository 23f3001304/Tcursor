use super::assets::{said, seen};
use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{may, must, Kind};
use crate::ai::director::ops::read::Args;
use crate::make::setup::Bench;
use crate::make::watch::Watch;
use crate::make::{self, job, split, Ask, What};
use crate::platform::secrets;
use crate::shelf::{self, Asset};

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

pub const SPLIT_PICTURE: Tool = Tool {
    name: "split_picture",
    title: "Taking a picture apart",
    say: "Takes a photo or a scene from the shelf apart into two new assets, both as large as the picture: what stands in front, cut out, and the place behind it as it looks without it. A graphic lays them on each other and moves them at different speeds, with words between them if you like, and a still photo becomes a room. Read how_to with assets first. It takes about a minute and counts as a made picture.",
    timed: false,
    fields: &[
        must("id", Kind::Id, "The photo or scene, not cut out. One thing has to stand clearly in front, all of it inside the picture."),
        must("front", Kind::Words(80), "What stands in front, in a few words: \"the man in the hat\"."),
    ],
    run: apart,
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
fn bench(making: &Making, what: What) -> Result<Bench, String> {
    let not = |why: String| {
        format!("{why} Only the user can do that, and it is up to them. Do without it: letters, light, data, pieces of an interface, the recording itself. Do NOT build the thing out of shapes instead. Say in finish which pictures would help.")
    };
    let bench = making.bench.clone();
    let bench = bench.ok_or_else(|| not("Making pictures is not possible here.".into()))?;
    job::ready(&bench, secrets().as_ref(), what).map_err(not)?;
    if making.count == MOST {
        return Err(format!(
            "That were {MOST} already. Work with what is there."
        ));
    }
    Ok(bench)
}

fn shown(all: &[&Asset]) -> Vec<Vec<u8>> {
    let one = |a: &&Asset| shelf::image(&a.id, 0.0).and_then(|(_, i)| seen(&i));
    all.iter().filter_map(one).collect()
}

fn apart(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let making = &mut w.making;
    let bench = bench(making, What::Picture)?;
    let id = a.text("id").unwrap_or_default();
    let front = a.text("front").unwrap_or_default();
    let two = split::split(&bench, secrets().as_ref(), &id, &front, &making.watch)?;
    making.count += 1;
    let mut reply = Reply::text(format!(
        "In front: {}\nThe place behind it: {}\nLay both at the same x, y, w and h, the place first.",
        said(&two.front),
        said(&two.back)
    ));
    reply.pictures = shown(&[&two.front, &two.back]);
    Ok(reply)
}

fn made(w: &mut Workspace, a: &Args, what: What) -> Result<Reply, String> {
    let making = &mut w.making;
    let bench = bench(making, what)?;
    let ask = Ask {
        what,
        say: a.text("say").unwrap_or_default(),
        kind: a.get("kind").unwrap_or_default(),
        like: a.get("like").unwrap_or_default(),
        size: size(a.text("shape")),
        seed: a.get("seed"),
    };
    let one = job::make(&bench, secrets().as_ref(), ask, &making.watch)?;
    making.count += 1;
    let mut reply = Reply::text(format!("It is on the shelf as {}", said(&one)));
    reply.pictures = shown(&[&one]);
    Ok(reply)
}

#[cfg(test)]
#[path = "making_tests.rs"]
mod tests;
