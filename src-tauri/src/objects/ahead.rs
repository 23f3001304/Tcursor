use super::job::{self, Bench};
use super::watch::Watch;
use crate::edit::object::Object;
use crate::session::paths::ProjectPaths;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const EVERY: Duration = Duration::from_millis(100);

// Finds what a film needs and is not there yet, one after the other. Answers what could not be found, and why.
pub fn ahead(
    b: &Bench,
    paths: &ProjectPaths,
    open: &[Object],
    stop: &AtomicBool,
    tell: &dyn Fn(f32),
) -> Vec<String> {
    let (own, part) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(0.0)));
    let to = part.clone();
    let say = move |v: f32| *to.lock().unwrap_or_else(|e| e.into_inner()) = v;
    let watch = Watch::new(move |now| say(now.part), own.clone());
    let one = |(i, o): (usize, &Object)| {
        let at = |i: usize| i as f32 / open.len() as f32;
        let why = job::find(b, paths, o, &watch.within(at(i), at(i + 1))).err()?;
        let name = &o.name;
        Some(format!(
            "\"{name}\" was not found, so what is only for it is left out. {why}"
        ))
    };
    std::thread::scope(|s| {
        let work = s.spawn(|| open.iter().enumerate().filter_map(one).collect());
        while !work.is_finished() {
            if stop.load(Ordering::Relaxed) {
                own.store(true, Ordering::Relaxed);
            }
            tell(*part.lock().unwrap_or_else(|e| e.into_inner()));
            std::thread::sleep(EVERY);
        }
        work.join().unwrap_or_default()
    })
}

// The same for an export. The first half of its progress is for this if anything has to be found: the answer says
// where the progress goes on.
pub fn for_export(
    paths: &ProjectPaths,
    stop: &AtomicBool,
    on_progress: &dyn Fn(u8),
) -> (u8, Vec<String>) {
    const HALF: u8 = 50;
    let doc = crate::edit::seed::load_or_seed(paths);
    let open = job::missing(paths, &doc.objects);
    if open.is_empty() {
        return (0, Vec::new());
    }
    let tell = |v: f32| on_progress((v * HALF as f32) as u8);
    let missed = ahead(&Bench::of_user(), paths, &open, stop, &tell);
    (HALF, missed)
}

#[cfg(test)]
#[path = "ahead_tests.rs"]
mod tests;
