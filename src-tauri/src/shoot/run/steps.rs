use super::play::Player;
use super::stage::Touch;
use crate::shoot::eyes::names::{self, Match, Want};
use crate::shoot::eyes::Found;
use crate::shoot::hand;
use crate::shoot::page::thing::Thing;
use crate::shoot::steps::never::{self, plain};
use crate::shoot::steps::{Act, Step};

const PER_SEC: f32 = 60.0;
const PRESS: f32 = 0.09;
// How long something may take to appear.
const APPEAR: f32 = 20.0;
const AFTER_CLICK: f32 = 2.5;
const READ: f32 = 0.6;

type Done = (Option<[f32; 4]>, Option<u32>);

impl Player<'_> {
    fn rehearsing(&self) -> bool {
        self.known.is_none()
    }

    pub(super) fn step(&mut self, nth: usize, s: &Step) -> Result<Done, String> {
        let done = match s.act {
            Act::Open => {
                self.stage.open(&s.text)?;
                self.settle(AFTER_CLICK)?;
                (None, None)
            }
            Act::Wait if s.on.is_empty() => {
                self.wait(s.secs)?;
                return Ok((None, None));
            }
            Act::Wait => return Ok((Some(self.appears(&s.on, APPEAR)?), None)),
            Act::Click => self.twice(nth, s, Self::click)?,
            Act::Type => self.twice(nth, s, Self::write)?,
            Act::Press => {
                if s.text == "Enter" {
                    let has = self.stage.focus()?;
                    has.map_or(Ok(()), |t| never::enter(&t, self.may))?;
                }
                self.stage.key(&s.text)?;
                self.taken.typing.push(self.ms());
                self.settle(AFTER_CLICK)?;
                self.stayed()?;
                (None, None)
            }
            Act::Scroll | Act::Hover => {
                let f = self.find(nth, &s.on, Want::See, false)?;
                self.keep(nth, &f)?;
                let f = self.bring(f, s.act == Act::Scroll)?;
                if s.act == Act::Hover {
                    self.go(&f, &s.on)?;
                    self.settle(1.0)?;
                }
                (Some(f.thing.at), None)
            }
            Act::Drag => self.drag(nth, s)?,
            Act::Moment => return Ok((None, None)),
        };
        if !s.sees.is_empty() {
            self.appears(&s.sees, 5.0).map_err(|_| {
                format!("Afterwards \"{}\" should be there, but it is not.", s.sees)
            })?;
        }
        self.rest(READ + hand::between(&s.on, 9, 0.0, 0.2))?;
        Ok(done)
    }

    // Once more another way when it did not work. Only in the rehearsal, so that no film shows it.
    fn twice(
        &mut self,
        nth: usize,
        s: &Step,
        act: fn(&mut Self, usize, &Step, bool) -> Result<Option<Done>, String>,
    ) -> Result<Done, String> {
        if let Some(done) = act(self, nth, s, false)? {
            return Ok(done);
        }
        if self.rehearsing() {
            if let Some(done) = act(self, nth, s, true)? {
                return Ok(done);
            }
        }
        Err(match s.act {
            Act::Type => format!("\"{}\" does not take the words \"{}\".", s.on, s.text),
            _ => format!("Nothing happens after a click on \"{}\".", s.on),
        })
    }

    fn go(&mut self, f: &Found, seed: &str) -> Result<[f32; 2], String> {
        let at = self.aim(f, seed)?;
        self.glide(at, f.thing.at[2].min(f.thing.at[3]), seed)?;
        Ok(at)
    }

    // INVARIANT: what lies under the pointer right now decides, not what was there when it set out.
    fn press(&mut self) -> Result<u32, String> {
        let at = self.at;
        if let Some(t) = self.stage.under(at)? {
            never::pressing(&t, self.may)?;
        }
        let ms = self.ms();
        self.touch(at, Touch::Down)?;
        self.wait(PRESS)?;
        self.touch(at, Touch::Up)?;
        Ok(ms)
    }

    // It is still on its site, and nobody asks whether it is a human.
    fn stayed(&mut self) -> Result<(), String> {
        if let Some(to) = self.stage.turned_away() {
            let short: String = to
                .split(['?', '#'])
                .next()
                .unwrap_or_default()
                .chars()
                .take(80)
                .collect();
            return Err(format!(
                "This leads away, to {short}. A demo stays where it began."
            ));
        }
        let (title, words) = self.stage.words()?;
        match never::human(&title, &words) {
            true => Err(never::HUMAN.into()),
            false => Ok(()),
        }
    }

    fn click(&mut self, nth: usize, s: &Step, other: bool) -> Result<Option<Done>, String> {
        let f = self.find(nth, &s.on, Want::Press, other)?;
        never::pressing(&f.thing, self.may)?;
        self.keep(nth, &f)?;
        let f = self.bring(f, false)?;
        self.go(&f, &s.on)?;
        self.rest(hand::between(&s.on, 7, 0.2, 0.35))?;
        let before = match self.rehearsing() {
            true => Some(self.stage.view(None)?),
            false => None,
        };
        let ms = self.press()?;
        self.settle(AFTER_CLICK)?;
        self.stayed()?;
        let did = Some((Some(f.thing.at), Some(ms)));
        let Some(before) = before else {
            return Ok(did);
        };
        let came = !s.sees.is_empty() && self.there(&s.sees)?.is_some();
        // What was asked to be seen says more than any other change of the picture.
        let worked = came || s.sees.is_empty() && self.stage.view(None)? != before;
        Ok(did.filter(|_| worked || !s.sees.is_empty() && self.appears(&s.sees, 5.0).is_ok()))
    }

    fn write(&mut self, nth: usize, s: &Step, other: bool) -> Result<Option<Done>, String> {
        never::words(&s.text)?;
        let f = self.find(nth, &s.on, Want::Fill, other)?;
        never::typing(&f.thing)?;
        self.keep(nth, &f)?;
        let f = self.bring(f, false)?;
        let has =
            |p: &mut Self| Ok::<_, String>(p.stage.focus()?.is_some_and(|t| t.id == f.thing.id));
        let mut ms = None;
        if !has(self)? || self.rehearsing() && other {
            self.go(&f, &s.on)?;
            self.rest(hand::between(&s.on, 7, 0.15, 0.3))?;
            ms = Some(self.press()?);
            self.settle(1.0)?;
        }
        // INVARIANT: what has the keys decides, since a page may have given them to something else.
        let Some(to) = self.stage.focus()?.filter(|t| t.field.is_some()) else {
            return Ok(None);
        };
        never::typing(&to)?;
        self.rest(0.25)?;
        let mut late = 0.0;
        for (c, pause) in s.text.chars().zip(hand::letters(&s.text, &s.on)) {
            late += pause * PER_SEC / 1000.0;
            while late >= 1.0 {
                self.pass()?;
                late -= 1.0;
            }
            self.stage.letter(c)?;
            self.taken.typing.push(self.ms());
        }
        self.settle(1.0)?;
        self.stayed()?;
        let now = self.stage.again(to.id)?.and_then(|t| t.field);
        let holds = now.is_none_or(|f| plain(&f.holds).contains(&plain(&s.text)));
        Ok(holds.then_some((Some(f.thing.at), ms)))
    }

    fn drag(&mut self, nth: usize, s: &Step) -> Result<Done, String> {
        let f = self.find(nth, &s.on, Want::See, false)?;
        never::pressing(&f.thing, self.may)?;
        self.keep(nth, &f)?;
        let f = self.bring(f, false)?;
        self.go(&f, &s.on)?;
        self.rest(0.25)?;
        let ([w, h], from) = (self.stage.size(), self.at);
        let to = [
            (from[0] + s.by[0] * w).clamp(4.0, w - 4.0),
            (from[1] + s.by[1] * h).clamp(4.0, h - 4.0),
        ];
        // Letting go over something is a deed as well.
        if let Some(t) = self.stage.under(to)?.filter(|t| t.id != f.thing.id) {
            never::pressing(&t, self.may)?;
        }
        if let Some(t) = self.stage.under(from)? {
            never::pressing(&t, self.may)?;
        }
        let ms = self.ms();
        self.touch(from, Touch::Down)?;
        self.wait(0.12)?;
        // A pull is slower than a way through the air.
        let way = hand::path(from, to, 14.0, &s.on);
        for at in way {
            self.touch(at, Touch::Move)?;
            self.pass()?;
        }
        self.wait(0.12)?;
        self.touch(to, Touch::Up)?;
        self.settle(AFTER_CLICK)?;
        self.stayed()?;
        Ok((Some(f.thing.at), Some(ms)))
    }

    // What is there by its name or by the words of the page, also outside of the picture.
    fn there(&mut self, what: &str) -> Result<Option<Thing>, String> {
        let (size, all) = (self.stage.size(), self.stage.things()?);
        let one = match names::find(&all, what, Want::See, size) {
            Match::One(i) => Some(i),
            Match::Several(v) => v.first().copied(),
            Match::None => None,
        };
        Ok(one.map(|i| all[i].clone()))
    }

    fn appears(&mut self, what: &str, most: f32) -> Result<[f32; 4], String> {
        let size = self.stage.size();
        let mut outside = 0;
        for n in 0..(most * PER_SEC) as u32 {
            if n % 10 == 0 {
                match self.there(what)? {
                    Some(t) if t.shown(size) > 0.3 => return Ok(t.at),
                    // It may still be sliding in. When it is not, a person would scroll to it.
                    Some(thing) if outside == 6 => {
                        return Ok(self.bring(Found { thing, at: None }, true)?.thing.at);
                    }
                    Some(_) => outside += 1,
                    None => outside = 0,
                }
            }
            self.pass()?;
        }
        Err(format!("\"{what}\" did not appear."))
    }
}
