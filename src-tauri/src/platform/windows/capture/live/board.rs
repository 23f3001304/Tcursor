use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::shrink::Shrink;
use super::Changes;
use crate::ports::capture::TargetPicture;

pub(super) const BEAT: Duration = Duration::from_millis(33);

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Over {
    Stopped,
    Gone,
}

// Where a picture comes from once it is asked for.
pub(super) trait Easel: Send {
    fn read(&mut self) -> Option<TargetPicture>;
}

struct State<E> {
    easel: Option<E>,
    fresh: bool,
    over: Option<Over>,
}

// The capture leaves its newest frame here and goes on. The thread that shows it takes what is newest
// at that moment, so frames are skipped while it is busy, but never the last one.
pub(super) struct Board<E = Shrink> {
    state: Mutex<State<E>>,
    news: Condvar,
}

impl<E: Easel> Board<E> {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(State {
                easel: None,
                fresh: false,
                over: None,
            }),
            news: Condvar::new(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State<E>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn change(&self, put: impl FnOnce(&mut Option<E>)) {
        let mut state = self.state();
        put(&mut state.easel);
        state.fresh = true;
        self.news.notify_all();
    }

    pub fn end(&self, how: Over) {
        self.state().over.get_or_insert(how);
        self.news.notify_all();
    }

    pub fn show(&self, mut to: Changes) {
        loop {
            let idle = |s: &mut State<E>| !s.fresh && s.over.is_none();
            let waited = self.news.wait_while(self.state(), idle);
            let mut state = waited.unwrap_or_else(|e| e.into_inner());
            if state.over == Some(Over::Stopped) {
                return;
            }
            let began = Instant::now();
            // A target that is gone has still left a last picture.
            if !std::mem::take(&mut state.fresh) {
                return to.over();
            }
            let picture = state.easel.as_mut().and_then(E::read);
            drop(state);
            to.put(picture);
            let left = BEAT.saturating_sub(began.elapsed());
            let _ = self
                .news
                .wait_timeout_while(self.state(), left, |s| s.over.is_none());
        }
    }
}
