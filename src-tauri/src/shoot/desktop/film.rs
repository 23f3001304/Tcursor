use super::window::Window;
use crate::platform::{open_window, Platform};
use crate::ports::capture::TargetId;
use crate::session::paths::takes_dir;
use crate::session::record::emit::TakeHooks;
use crate::session::record::recorder::{start_take, Recorder, TakeSpec};
use crate::session::record::recorder_stop::stop_take;
use crate::shell::brand_icon;
use crate::shoot::eyes::{self, Eyes, NO_EYES};
use crate::shoot::run::{plan, Player, Stop, Watch};
use crate::shoot::steps::{Shot, Step};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const LEAD_IN: Duration = Duration::from_millis(400);

fn stage(at: &str, platform: &Arc<Platform>) -> Result<Window, String> {
    let (look, hand) = open_window(TargetId::from_arg(Some(at)), platform)?;
    Window::new(look, hand)
}

// Plays the steps in the window while the ordinary recorder films it. There is no rehearsal, because nobody
// could take back what it did in there.
pub fn film(
    shot: &Shot,
    name: &str,
    platform: &Arc<Platform>,
    recorder: &Recorder,
    hooks: TakeHooks,
    watch: &Watch,
) -> Result<PathBuf, Stop> {
    shot.check()?;
    let mut eyes = eyes::engine::open(watch)?;
    let stage = stage(&shot.at, platform)?;
    let spec = TakeSpec {
        base: takes_dir(),
        project_name: name.into(),
        mic_id: None,
        target_id: Some(shot.at.clone()),
        system_audio: false,
        game_mode: false,
    };
    let folder = PathBuf::from(start_take(spec, hooks, platform, recorder)?);
    brand_icon::set_recording(true);
    let played = play(stage, eyes.as_mut(), shot, watch);
    end(recorder, folder, played)
}

fn play(mut stage: Window, eyes: &mut dyn Eyes, shot: &Shot, watch: &Watch) -> Result<(), Stop> {
    std::thread::sleep(LEAD_IN);
    let mut p = Player::new(&mut stage, eyes, watch, 1.0, None);
    p.may = shot.may();
    p.play(&shot.steps)
}

// INVARIANT: the recorder stops however the demo ended, and only a whole one is kept.
fn end(recorder: &Recorder, folder: PathBuf, played: Result<(), Stop>) -> Result<PathBuf, Stop> {
    let stopped = stop_take(recorder, &|| brand_icon::set_recording(false));
    let ended = played.and_then(|()| stopped.map(drop).map_err(Stop::from));
    if ended.is_err() {
        let _ = std::fs::remove_dir_all(&folder);
    }
    ended.map(|()| folder)
}

// Finds the steps by trying them in the window, which only somebody who sees can do.
pub fn propose(
    at: &str,
    show: &str,
    platform: &Arc<Platform>,
    watch: &Watch,
) -> Result<Vec<Step>, String> {
    let mut eyes = eyes::engine::open(watch)?;
    if !eyes.see() {
        return Err(NO_EYES.into());
    }
    plan(&mut stage(at, platform)?, eyes.as_mut(), show, watch)
}

#[cfg(test)]
#[path = "film_tests.rs"]
mod tests;
