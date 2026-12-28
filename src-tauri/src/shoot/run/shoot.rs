use super::play::{Player, Stop};
use super::stage::Stage;
use super::watch::Watch;
use crate::session::paths::ProjectPaths;
use crate::shoot::browser::Browser;
use crate::shoot::eyes::Eyes;
use crate::shoot::film::roll::Roll;
use crate::shoot::film::{keep, Mark};
use crate::shoot::page::Set;
use crate::shoot::steps::{Shot, Site};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Done {
    pub secs: f32,
    pub marks: Vec<Mark>,
    // What was done about cookie questions.
    pub tidied: Vec<String>,
}

// How much longer rests get so that the whole comes near to the wished length. A demo that rushes or drags is
// worse than one of another length.
fn calm(wish: f32, whole: f32, rested: f32) -> f32 {
    if wish <= 0.0 || rested <= 0.0 {
        return 1.0;
    }
    ((wish - whole + rested) / rested).clamp(0.6, 3.0)
}

// Walks through once without filming, then films in one go. INVARIANT: a folder is only written when the
// rehearsal went well, and taken away again when filming does not.
pub fn shoot(
    shot: &Shot,
    paths: &ProjectPaths,
    web: Browser,
    eyes: &mut dyn Eyes,
    watch: &Watch,
) -> Result<Done, Stop> {
    shot.check()?;
    let site = Site::of(&shot.at)?;
    let mut set = Set::new(web, shot.tall)?;
    set.close_the_door(site.clone())?;
    watch.say("Opening the page", 0.02);
    set.open(&site.address)?;
    let memory = set.memory()?;
    let (w, h) = set.pixels();
    let sharp = w as f32 / set.size()[0];

    let trying = watch.within(0.05, 0.3);
    let mut p = Player::new(&mut set, eyes, &trying, sharp, None);
    p.may = shot.may();
    p.play(&shot.steps)?;
    let (kept, calm) = (p.kept.clone(), calm(shot.secs, p.secs(), p.rested));

    watch.say("Setting everything back", 0.3);
    set.remember(&memory)?;
    set.open(&site.address)?;
    let folder = &paths.folder;
    paths
        .ensure()
        .map_err(|e| format!("The recording cannot be saved: {e}"))?;
    let done = film(
        shot,
        paths,
        &mut set,
        eyes,
        &watch.within(0.32, 0.98),
        (w, h),
        kept,
        calm,
    );
    if done.is_err() {
        set.roll = None;
        let _ = std::fs::remove_dir_all(folder);
    }
    done
}

#[allow(clippy::too_many_arguments)]
fn film(
    shot: &Shot,
    paths: &ProjectPaths,
    set: &mut Set,
    eyes: &mut dyn Eyes,
    watch: &Watch,
    size: (u32, u32),
    kept: Vec<super::Kept>,
    calm: f32,
) -> Result<Done, Stop> {
    let claim = crate::session::record::keep::claim::Claim::take(&paths.folder);
    set.roll = Some(Roll::start(&paths.video(), size)?);
    let sharp = size.0 as f32 / set.size()[0];
    let mut p = Player::new(set, eyes, watch, sharp, Some(kept));
    p.calm = calm;
    p.may = shot.may();
    p.play(&shot.steps)?;
    let (taken, secs) = (std::mem::take(&mut p.taken), p.secs());
    let roll = set.roll.take().ok_or("The film is gone.".to_string())?;
    let frames = roll.end()?;
    let marks = taken.marks.clone();
    keep(paths, taken, size, frames)?;
    if let Some(c) = claim {
        c.release();
    }
    let mut tidied = std::mem::take(&mut set.tidied);
    tidied.sort();
    tidied.dedup();
    Ok(Done {
        secs,
        marks,
        tidied,
    })
}

#[cfg(test)]
#[path = "shoot_tests.rs"]
mod tests;
