use super::job::{self, Bench};
use super::watch::{Now, Watch, STOPPED};
use super::{file, mark};
use crate::edit::object::Object;
use crate::session::paths::ProjectPaths;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

// How far the objects of the open project are.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct State {
    pub folder: PathBuf,
    // The ids of those whose shape is there.
    pub found: Vec<String>,
    pub now: Option<Busy>,
    // The ids of those that were not found, and why.
    pub trouble: Vec<(String, String)>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Busy {
    pub id: String,
    #[serde(flatten)]
    pub now: Now,
    // About how many seconds it still takes.
    pub left_s: Option<u32>,
}

// When the first picture was done, and how much of all of it that was. What came before is loading and says nothing
// about the rest.
#[derive(Default)]
struct Pace(Option<(Instant, f32)>);

impl Pace {
    // None before there is enough to go by.
    fn left(&mut self, at: Instant, part: f32) -> Option<u32> {
        const ENOUGH: Duration = Duration::from_secs(3);
        if part <= 0.0 {
            return None;
        }
        let (since, done) = *self.0.get_or_insert((at, part));
        let took = at.duration_since(since);
        (took >= ENOUGH && part > done)
            .then(|| (took.as_secs_f32() * (1.0 - part) / (part - done)).round() as u32)
    }
}

#[derive(Default)]
struct Inner {
    folder: PathBuf,
    objects: Vec<Object>,
    now: Option<(u64, Busy, Arc<AtomicBool>)>,
    pace: Pace,
    given_up: HashMap<u64, String>,
    working: bool,
}

// Finds objects one after the other, beside everything else.
#[derive(Default)]
pub struct Desk(Mutex<Inner>);

type Tell = Arc<dyn Fn(State) + Send + Sync>;

impl Inner {
    fn paths(&self) -> ProjectPaths {
        ProjectPaths {
            folder: self.folder.clone(),
        }
    }

    fn state(&self) -> State {
        let paths = self.paths();
        let there = |o: &&Object| file(&paths, o).exists();
        let why = |o: &Object| {
            let why = self.given_up.get(&mark(o))?;
            Some((o.id.clone(), why.clone()))
        };
        State {
            folder: self.folder.clone(),
            found: self
                .objects
                .iter()
                .filter(there)
                .map(|o| o.id.clone())
                .collect(),
            now: self.now.as_ref().map(|(_, busy, _)| busy.clone()),
            trouble: self.objects.iter().filter_map(why).collect(),
        }
    }

    fn next(&self) -> Option<Object> {
        let mut open = job::missing(&self.paths(), &self.objects).into_iter();
        open.find(|o| !self.given_up.contains_key(&mark(o)))
    }
}

impl Desk {
    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    // The objects as they are now. What nobody wants any more is stopped, and what is missing is looked for. `again` is
    // one that was given up.
    pub fn want(
        self: &Arc<Self>,
        b: Bench,
        folder: PathBuf,
        objects: Vec<Object>,
        again: Option<String>,
        tell: Tell,
    ) -> State {
        let mut all = self.inner();
        if all.folder != folder {
            all.given_up.clear();
        }
        (all.folder, all.objects) = (folder, objects);
        if let Some(o) = all.objects.iter().find(|o| Some(&o.id) == again.as_ref()) {
            let own = mark(o);
            all.given_up.remove(&own);
        }
        if let Some((own, _, stop)) = &all.now {
            if !all.objects.iter().any(|o| mark(o) == *own) {
                stop.store(true, Ordering::Relaxed);
            }
        }
        if !all.working && all.next().is_some() {
            all.working = true;
            let desk = self.clone();
            std::thread::spawn(move || desk.work(b, tell));
        }
        all.state()
    }

    pub fn state(&self) -> State {
        self.inner().state()
    }

    pub fn busy(&self) -> bool {
        self.inner().working
    }

    // Leaves off what is being looked for, and does not begin with it again by itself.
    pub fn stop(&self) {
        if let Some((_, _, stop)) = &self.inner().now {
            stop.store(true, Ordering::Relaxed);
        }
    }

    fn work(self: Arc<Self>, b: Bench, tell: Tell) {
        loop {
            let stop = Arc::new(AtomicBool::new(false));
            let (o, paths) = {
                let mut all = self.inner();
                let Some(o) = all.next() else {
                    (all.now, all.working) = (None, false);
                    let state = all.state();
                    drop(all);
                    return tell(state);
                };
                let busy = Busy {
                    id: o.id.clone(),
                    ..Busy::default()
                };
                all.now = Some((mark(&o), busy, stop.clone()));
                all.pace = Pace::default();
                tell(all.state());
                (o, all.paths())
            };
            let (desk, to) = (self.clone(), tell.clone());
            let watch = Watch::new(move |now| desk.say(now, &to), stop);
            let done = job::find(&b, &paths, &o, &watch);
            let mut all = self.inner();
            // One that has been changed since is not one that was given up.
            let wanted = all.objects.iter().any(|a| mark(a) == mark(&o));
            if let Err(why) = done {
                if wanted || why != STOPPED {
                    all.given_up.insert(mark(&o), why);
                }
            }
        }
    }

    fn say(&self, now: Now, tell: &Tell) {
        let mut all = self.inner();
        let left_s = all.pace.left(Instant::now(), now.part);
        let Some((_, busy, _)) = &mut all.now else {
            return;
        };
        // Whole percents are enough to look at.
        let step = |n: &Now| (n.part * 100.0) as u32;
        if busy.now.line == now.line && step(&busy.now) == step(&now) {
            return;
        }
        (busy.now, busy.left_s) = (now, left_s);
        let state = all.state();
        drop(all);
        tell(state);
    }
}

#[cfg(test)]
#[path = "desk_tests.rs"]
mod tests;
