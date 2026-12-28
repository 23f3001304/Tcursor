use super::fetch::{self, begun, STOPPED};
use super::told::{All, Line, Now, State};
use super::{moving, File, Pack, Place};
use crate::card::turn::{hold, making, seeing, With};
use crate::card::Card;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const IN_USE: &str = "TCursor is using its models right now. Wait until that is done.";
const WAIT: &str = "Models are being downloaded. Wait until that is done, or stop it first.";
const TWICE: &str = "Another window of TCursor is downloading models already.";
// The key under which the moving to another folder is told.
pub const FOLDER: &str = "folder";

#[derive(Default)]
struct Inside {
    nth: u64,
    waiting: VecDeque<&'static Pack>,
    now: Option<(&'static Pack, Arc<AtomicBool>)>,
    // Whether somebody works off what waits.
    works: bool,
    moving: Option<Arc<AtomicBool>>,
    why: HashMap<&'static str, String>,
}

type Tell = Box<dyn Fn(Now) + Send + Sync>;

// Where models are asked for, one after the other. It goes on when the page that asked is closed.
pub struct Desk {
    place: Place,
    all: &'static [&'static Pack],
    tell: Tell,
    inside: Mutex<Inside>,
}

fn same(a: &Pack, b: &Pack) -> bool {
    a.key == b.key
}

// Nobody uses a model for as long as the answer lives. Or why that cannot be had.
fn resting(own: &Path) -> Result<[std::fs::File; 2], String> {
    if crate::asr::commands::listening() {
        return Err(IN_USE.into());
    }
    let no = &mut || Err(IN_USE.to_string());
    Ok([seeing(own, With::Nobody, no)?, making(own, no)?])
}

impl Desk {
    pub fn new(place: Place, all: &'static [&'static Pack], tell: Tell) -> Arc<Self> {
        Arc::new(Self {
            place,
            all,
            tell,
            inside: Mutex::default(),
        })
    }

    fn held(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn named(&self, key: &str) -> Result<&'static Pack, String> {
        let found = self.all.iter().copied().find(|p| p.key == key);
        found.ok_or_else(|| format!("There is nothing called \"{key}\" to download."))
    }

    // Whether another one brings the same file.
    fn shared(&self, pack: &Pack, f: &File) -> bool {
        let mut others = self.all.iter().filter(|p| !same(p, pack));
        others.any(|p| p.files.iter().any(|o| o.to == f.to))
    }

    // A program that several models need says nothing about any one of them.
    fn begun(&self, folder: &Path, pack: &Pack) -> bool {
        let own = |f: &&File| !self.shared(pack, f);
        pack.files.iter().filter(own).any(|f| begun(folder, f))
    }

    fn line(&self, i: &Inside, folder: &Path, pack: &'static Pack) -> Line {
        let bytes = fetch::whole(pack);
        let left = fetch::missing(folder, pack);
        let begun = self.begun(folder, pack);
        let why = i.why.get(pack.key).cloned().unwrap_or_default();
        let state = match () {
            _ if i.now.as_ref().is_some_and(|(p, _)| same(p, pack)) => State::Fetching,
            _ if i.waiting.iter().any(|p| same(p, pack)) => State::Waiting,
            _ if left == 0 => State::Ready,
            _ if !why.is_empty() => State::Failed,
            _ if begun => State::Part,
            _ => State::Missing,
        };
        Line {
            key: pack.key,
            bytes,
            have: if begun { bytes - left } else { 0 },
            state,
            why,
        }
    }

    pub fn all(&self) -> All {
        let mut i = self.held();
        i.nth += 1;
        let folder = self.place.folder();
        let mut near = folder.as_path();
        while let Some(up) = near.parent().filter(|_| !near.exists()) {
            near = up;
        }
        All {
            nth: i.nth,
            packs: self.all.iter().map(|p| self.line(&i, &folder, p)).collect(),
            free: crate::platform::free_bytes(near),
            card: Card::now(),
            moving: i.moving.is_some(),
            why: i.why.get(FOLDER).cloned().unwrap_or_default(),
            folder,
        }
    }

    fn say(&self) {
        (self.tell)(Now::All(self.all()));
    }

    // Puts it, and what it needs, at the end of those that wait.
    pub fn fetch(self: &Arc<Self>, key: &str) -> Result<(), String> {
        let pack = self.named(key)?;
        let folder = self.place.folder();
        let mut i = self.held();
        if i.moving.is_some() {
            return Err("The models are being moved. Wait until that is done.".into());
        }
        for p in pack.needs.iter().copied().chain([pack]) {
            let on = i.now.as_ref().is_some_and(|(n, _)| same(n, p));
            if on || i.waiting.iter().any(|w| same(w, p)) || fetch::missing(&folder, p) == 0 {
                continue;
            }
            i.why.remove(p.key);
            i.waiting.push_back(p);
        }
        if !i.works && !i.waiting.is_empty() {
            i.works = true;
            let own = self.clone();
            std::thread::spawn(move || own.work());
        }
        Ok(())
    }

    fn work(&self) {
        while let Some((pack, stop)) = self.next() {
            self.say();
            let got = self.get(pack, &stop);
            let mut i = self.held();
            i.now = None;
            if let Err(e) = got {
                // What needs this one is of no use without it.
                i.waiting.retain(|w| !w.needs.iter().any(|n| same(n, pack)));
                if e != STOPPED {
                    i.why.insert(pack.key, e);
                }
            }
        }
        self.say();
    }

    fn next(&self) -> Option<(&'static Pack, Arc<AtomicBool>)> {
        let mut i = self.held();
        i.now = i.waiting.pop_front().map(|p| (p, Arc::default()));
        i.works = i.now.is_some();
        i.now.clone()
    }

    fn get(&self, pack: &'static Pack, stop: &AtomicBool) -> Result<(), String> {
        // INVARIANT: two programs never write into the same file.
        let lock = self.place.own.join("downloading.lock");
        let _one = hold(&lock, With::Nobody, &mut || Err(TWICE.into()))?;
        let whole = fetch::whole(pack) as f32;
        let tell = |have: u64| (self.tell)(Now::Far(pack.key, have as f32 / whole));
        fetch::get(&self.place.folder(), pack, &tell, &|| {
            stop.load(Ordering::Relaxed)
        })
    }

    // Ends the downloading of one, or its waiting, or the moving. What is there of it stays.
    pub fn stop(&self, key: &str) {
        let mut i = self.held();
        i.waiting
            .retain(|w| w.key != key && !w.needs.iter().any(|n| n.key == key));
        let now = i.now.as_ref().filter(|(p, _)| p.key == key).map(|(_, s)| s);
        let moving = i.moving.as_ref().filter(|_| key == FOLDER);
        for stop in now.into_iter().chain(moving) {
            stop.store(true, Ordering::Relaxed);
        }
    }

    fn at_rest(&self, i: &Inside) -> Result<(), String> {
        match i.works || i.moving.is_some() {
            true => Err(WAIT.into()),
            false => Ok(()),
        }
    }

    pub fn remove(&self, key: &str) -> Result<(), String> {
        let pack = self.named(key)?;
        let mut i = self.held();
        self.at_rest(&i)?;
        let _rest = resting(&self.place.own)?;
        let folder = self.place.folder();
        let others = || self.all.iter().filter(|p| !same(p, pack));
        let needed = |f: &File| {
            let mut with = others().filter(|p| p.files.iter().any(|o| o.to == f.to));
            with.any(|p| self.begun(&folder, p))
        };
        i.why.remove(key);
        fetch::remove(&folder, pack, &needed)
    }

    // Everything goes to a folder the person picked, and later downloads too.
    pub fn shift(self: &Arc<Self>, picked: &Path) -> Result<(), String> {
        let mut i = self.held();
        self.at_rest(&i)?;
        let (from, to) = (self.place.folder(), self.place.picked(picked));
        if from == to {
            return Ok(());
        }
        let rest = resting(&self.place.own)?;
        i.why.remove(FOLDER);
        let stop = Arc::new(AtomicBool::new(false));
        i.moving = Some(stop.clone());
        let own = self.clone();
        std::thread::spawn(move || {
            let done = moving::shift(
                &from,
                &to,
                &|| own.place.keep(&to),
                &|far| (own.tell)(Now::Far(FOLDER, far)),
                &|| stop.load(Ordering::Relaxed),
            );
            drop(rest);
            let mut i = own.held();
            i.moving = None;
            if let Err(e) = done.map_err(|e| e.to_string()) {
                if e != STOPPED {
                    i.why.insert(FOLDER, e);
                }
            }
            drop(i);
            own.say();
        });
        Ok(())
    }
}

#[cfg(test)]
#[path = "desk_tests.rs"]
mod tests;
