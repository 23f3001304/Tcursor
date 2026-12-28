use super::browser::Browser;
use super::eyes::{self, Eyes};
use super::page::Set;
use super::run::stage::Stage;
use super::run::{plan, shoot, tell, Done, Player, Stop, Watch};
use super::steps::{Shot, Site, Step};
use crate::session::paths::{takes_dir, ProjectPaths};
use crate::session::project::recents;
use std::path::PathBuf;

// A name like that of any other recording.
pub fn new_name() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    format!("rec-{}", now.map_or(0, |d| d.as_millis()))
}

fn ready(at: &str, tall: bool, web: Option<Browser>) -> Result<Set, String> {
    let site = Site::of(at)?;
    let web = web.map_or_else(|| Browser::start(false), Ok)?;
    let mut set = Set::new(web, tall)?;
    set.close_the_door(site.clone())?;
    set.open(&site.address)?;
    Ok(set)
}

// Films a demo into a new recording and gives its folder. `web` is a browser the person signed in with.
pub fn film(shot: &Shot, web: Option<Browser>, watch: &Watch) -> Result<(PathBuf, Done), Stop> {
    shot.check()?;
    watch.say("Getting a browser ready", 0.0);
    let web = web.map_or_else(|| Browser::start(false), Ok)?;
    let (paths, mut eyes) = (
        ProjectPaths::new(&takes_dir(), &new_name()),
        eyes::engine::open(),
    );
    let done = shoot(shot, &paths, web, eyes.as_mut(), watch)?;
    recents::touch(&paths.folder.to_string_lossy());
    Ok((paths.folder, done))
}

// The steps TCursor would take to show something.
pub fn propose(at: &str, show: &str, tall: bool, watch: &Watch) -> Result<Vec<Step>, String> {
    let mut set = ready(at, tall, None)?;
    plan(&mut set, eyes::engine::open().as_mut(), show, watch)
}

// The page in words and boxes, after some steps if there are any.
pub fn look(at: &str, tall: bool, after: &[Step], watch: &Watch) -> Result<String, Stop> {
    if !after.is_empty() {
        let shot = Shot {
            at: at.into(),
            tall,
            steps: after.to_vec(),
            ..Shot::default()
        };
        shot.check()?;
    }
    let mut set = ready(at, tall, None)?;
    if !after.is_empty() {
        let mut eyes: Box<dyn Eyes> = eyes::engine::open();
        Player::new(&mut set, eyes.as_mut(), watch, 1.0, None).play(after)?;
    }
    Ok(tell(&mut set)?)
}
