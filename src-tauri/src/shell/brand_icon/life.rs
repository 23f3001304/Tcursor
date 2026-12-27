use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::sheet::{self, Sheet, HOP, OPENING, WAVES};
use crate::ports::system::{IconHandle, SystemPort, WindowHandle};

const BEAT: Duration = Duration::from_millis(1000 / sheet::FPS as u64);
// How soon an icon that stands still notices that the system lets things move again.
const REST: Duration = Duration::from_secs(5);
const HURRY: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mood {
    pub recording: bool,
    pub moves: bool,
    pub hops: u32,
}

// Which picture comes next.
pub(super) struct Reel {
    at: usize,
    hop: bool,
}

impl Reel {
    pub fn from(at: usize) -> Self {
        Self { at, hop: false }
    }

    pub fn hop(&mut self) {
        self.hop = true;
    }

    // A hop starts and ends with the sun at home, so the waves hurry on until it is there.
    pub fn next(&mut self) -> usize {
        let now = self.at;
        let on = match (WAVES.contains(&now), self.hop) {
            (true, true) if now == WAVES.start => WAVES.end,
            (true, true) => now + HURRY,
            _ => now + 1,
        };
        self.at = match WAVES.contains(&now) && on >= WAVES.end {
            true if std::mem::take(&mut self.hop) => HOP.start,
            true => WAVES.start,
            false if on == HOP.end => WAVES.start,
            false => on,
        };
        now
    }
}

// The icon in the taskbar: it moves, it stands still, or it says that a recording is on.
pub(super) struct Life {
    mood: Mutex<Mood>,
    news: Condvar,
}

impl Life {
    pub const fn new() -> Self {
        Self {
            mood: Mutex::new(Mood {
                recording: false,
                moves: true,
                hops: 0,
            }),
            news: Condvar::new(),
        }
    }

    fn mood(&self) -> MutexGuard<'_, Mood> {
        self.mood.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn change(&self, put: impl FnOnce(&mut Mood)) {
        put(&mut self.mood());
        self.news.notify_all();
    }

    // Goes on until the window is gone. None when there are no pictures to show.
    pub fn show(&self, system: &dyn SystemPort, window: WindowHandle, size: u32) -> Option<()> {
        let sheet = Sheet::open()?;
        let mut made: Vec<Option<IconHandle>> = vec![None; HOP.end];
        let mut picture = |n: usize| {
            if made[n].is_none() {
                let px = sheet::scaled(sheet.picture(n), sheet::SIZE, size)?;
                made[n] = system.make_icon(&px, size);
            }
            made[n]
        };
        let (px, side) = sheet::recording()?;
        let red = system.make_icon(&sheet::scaled(px, side, size)?, size)?;
        let mut reel = Reel::from(OPENING.start);
        let mut last = None;
        let mut hops = self.mood().hops;
        loop {
            let began = Instant::now();
            let mood = *self.mood();
            if std::mem::replace(&mut hops, mood.hops) != mood.hops {
                reel.hop();
            }
            let moves = !mood.recording && mood.moves && system.animations();
            let icon = if moves {
                picture(reel.next())?
            } else {
                reel = Reel::from(WAVES.start);
                match mood.recording {
                    true => red,
                    false => picture(WAVES.start)?,
                }
            };
            if last.replace(icon) != Some(icon) && !system.show_icon(window, icon) {
                return Some(());
            }
            let left = if moves { BEAT } else { REST }.saturating_sub(began.elapsed());
            let _ = self
                .news
                .wait_timeout_while(self.mood(), left, |m| *m == mood);
        }
    }
}
