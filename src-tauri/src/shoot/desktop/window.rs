use crate::ports::window::{HandPort, WindowPort};
use crate::shoot::page::thing::Thing;
use crate::shoot::run::stage::{Pulse, Stage, Touch, View};

// The picture counts as this many points wide, so that the hand moves as on a page.
const WIDE: f32 = 1280.0;
// So far, in pixels, the pointer may be from where it was put. More was the person.
const JITTER: f32 = 3.0;
// A program gets this many sixtieths of a second to show what a press did.
const ANSWER: u32 = 40;

pub const YOURS: &str = "You took over, so TCursor stopped.";
const OVER: &str = "Something else lies over the window there. Move it aside and start again.";
const AWAY: &str = "Another window came to the front, so TCursor stopped.";
const GONE: &str = "The window was moved or has another size now, so TCursor stopped.";

// An open window as a stage.
pub struct Window {
    look: Box<dyn WindowPort>,
    hand: Box<dyn HandPort>,
    // Left, top, width and height on the screen, in pixels.
    place: [f32; 4],
    // Where the pointer was put last.
    put: Option<[f32; 2]>,
    since: u32,
    held: bool,
    // The person took over once. It stays so.
    ended: bool,
}

impl Window {
    pub fn new(mut look: Box<dyn WindowPort>, mut hand: Box<dyn HandPort>) -> Result<Self, String> {
        super::closed::open_to_us(&look.program())?;
        let place = look.bounds()?;
        if place[2] < 200.0 || place[3] < 150.0 {
            return Err("The window is too small, or it is minimised.".into());
        }
        hand.raise();
        Ok(Self {
            look,
            hand,
            place,
            put: None,
            since: ANSWER,
            held: false,
            ended: false,
        })
    }

    fn sharp(&self) -> f32 {
        self.place[2] / WIDE
    }

    fn screen(&self, at: [f32; 2]) -> [f32; 2] {
        let k = self.sharp();
        [self.place[0] + at[0] * k, self.place[1] + at[1] * k]
    }

    fn here(&self, mut t: Thing) -> Thing {
        let (k, [x, y, w, h]) = (self.sharp(), t.at);
        t.at = [
            (x - self.place[0]) / k,
            (y - self.place[1]) / k,
            w / k,
            h / k,
        ];
        t
    }

    // INVARIANT: asked before everything that moves, presses or types.
    fn mine(&mut self) -> Result<(), String> {
        let [x, y] = self.hand.pointer();
        let moved = self
            .put
            .is_some_and(|p| (p[0] - x).abs() > JITTER || (p[1] - y).abs() > JITTER);
        self.ended |= moved || self.hand.person();
        match self.ended {
            true => Err(YOURS.into()),
            false => Ok(()),
        }
    }

    fn keys(&mut self) -> Result<(), String> {
        self.mine()?;
        match self.look.front() {
            true => Ok(()),
            false => Err(AWAY.into()),
        }
    }
}

impl Stage for Window {
    fn size(&self) -> [f32; 2] {
        [WIDE, self.place[3] / self.sharp()]
    }

    fn things(&mut self) -> Result<Vec<Thing>, String> {
        let all = self.look.parts()?;
        Ok(all.into_iter().map(|t| self.here(t)).collect())
    }

    fn under(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String> {
        let at = self.screen(at);
        Ok(self.look.at(at)?.map(|t| self.here(t)))
    }

    fn again(&mut self, id: u32) -> Result<Option<Thing>, String> {
        Ok(self.look.again(id)?.map(|t| self.here(t)))
    }

    fn reaches(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String> {
        let at = self.screen(at);
        Ok(self.look.ours(at) && self.look.holds(id, at)?)
    }

    fn focus(&mut self) -> Result<Option<Thing>, String> {
        Ok(self.look.focus()?.map(|t| self.here(t)))
    }

    fn words(&mut self) -> Result<(String, String), String> {
        Ok((self.look.title(), String::new()))
    }

    fn view(&mut self, part: Option<[f32; 4]>) -> Result<View, String> {
        self.look.picture(part)
    }

    fn pointer(&mut self) -> Option<[f32; 2]> {
        let ([x, y], k) = (self.hand.pointer(), self.sharp());
        let at = [(x - self.place[0]) / k, (y - self.place[1]) / k];
        let [w, h] = self.size();
        (at[0] > 0.0 && at[0] < w && at[1] > 0.0 && at[1] < h).then_some(at)
    }

    fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String> {
        self.mine()?;
        let to = self.screen(at);
        if how == Touch::Move {
            self.hand.go(to)?;
            self.put = Some(self.hand.pointer());
            return Ok(());
        }
        if how == Touch::Down {
            if self.look.bounds()? != self.place {
                return Err(GONE.into());
            }
            if !self.look.ours(to) {
                return Err(OVER.into());
            }
        }
        self.since = 0;
        self.held = how == Touch::Down;
        self.hand.button(self.held)
    }

    fn wheel(&mut self, at: [f32; 2], down: f32) -> Result<(), String> {
        self.mine()?;
        let to = self.screen(at);
        if !self.look.ours(to) {
            return Err(OVER.into());
        }
        self.since = 0;
        self.hand.wheel(down * self.sharp())
    }

    fn letter(&mut self, c: char) -> Result<(), String> {
        self.keys()?;
        self.hand.letter(c)
    }

    fn key(&mut self, name: &str) -> Result<(), String> {
        self.keys()?;
        self.since = 0;
        self.hand.key(name)
    }

    fn open(&mut self, _: &str) -> Result<(), String> {
        Err("An address can only be opened on a website.".into())
    }

    fn pass(&mut self) -> Result<Pulse, String> {
        self.mine()?;
        self.hand.wait();
        self.since += 1;
        Ok(Pulse {
            moved: true,
            busy: self.since < ANSWER,
        })
    }
}

impl Drop for Window {
    // A button that is still held would go on pulling whatever the person points at next.
    fn drop(&mut self) {
        if self.held {
            let _ = self.hand.button(false);
        }
    }
}

#[cfg(test)]
#[path = "window_tests.rs"]
mod tests;
