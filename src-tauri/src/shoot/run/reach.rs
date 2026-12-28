use super::play::{Kept, Player};
use super::stage::Touch;
use crate::shoot::eyes::names::Want;
use crate::shoot::eyes::{locate, Found};
use crate::shoot::hand;
use crate::shoot::page::thing::Thing;

const ROUNDS: usize = 3;

impl Player<'_> {
    // The thing a step names: from the rehearsal, or looked for now.
    pub(super) fn find(
        &mut self,
        nth: usize,
        on: &str,
        want: Want,
        other: bool,
    ) -> Result<Found, String> {
        let known = self.known.as_ref().and_then(|k| k.get(nth)).cloned();
        if let Some(k) = known.filter(|k| !k.name.is_empty()) {
            let same = |t: &&Thing| t.name == k.name && t.sort == k.sort;
            let all = self.stage.things()?;
            let mut like = all.iter().filter(same);
            if let Some(thing) = like.nth(k.nth).cloned() {
                let [x, y, w, h] = thing.at;
                let at = k.at.map(|p| [x + p[0] * w, y + p[1] * h]);
                return Ok(Found { thing, at });
            }
        }
        locate(self.stage, self.eyes, on, want, other)
    }

    pub(super) fn keep(&mut self, nth: usize, f: &Found) -> Result<(), String> {
        let all = self.stage.things()?;
        let same = |t: &&Thing| t.name == f.thing.name && t.sort == f.thing.sort;
        let place = all.iter().filter(same).position(|t| t.id == f.thing.id);
        let [x, y, w, h] = f.thing.at;
        self.kept.resize(nth + 1, Kept::default());
        self.kept[nth] = Kept {
            name: f.thing.name.clone(),
            sort: f.thing.sort,
            nth: place.unwrap_or(0),
            at: f
                .at
                .map(|p| [(p[0] - x) / w.max(1.0), (p[1] - y) / h.max(1.0)]),
        };
        Ok(())
    }

    fn now(&mut self, t: &Thing) -> Result<Thing, String> {
        let now = self.stage.again(t.id)?;
        now.ok_or(format!("\"{}\" went away before it was reached.", t.name))
    }

    // Moves the page until the thing stands well in the picture. Unless `always`, only when it does not yet.
    pub(super) fn bring(&mut self, f: Found, always: bool) -> Result<Found, String> {
        let [w, h] = self.stage.size();
        let part = self.stage.scroller(f.thing.id)?;
        let [ax, ay, aw, ah] = part.unwrap_or([0.0, 0.0, w, h]);
        let inside = |t: &Thing| {
            let [_, y, _, th] = t.at;
            y >= ay && y + th <= ay + ah
        };
        if !always && inside(&f.thing) {
            return Ok(f);
        }
        let mut t = f.thing.clone();
        if t.at[0] + t.at[2] <= 0.0 || t.at[0] >= w {
            return Err(format!(
                "\"{}\" lies outside the picture, to the side.",
                t.name
            ));
        }
        if part.is_some() {
            let [x, y] = self.at;
            if !(ax..ax + aw).contains(&x) || !(ay..ay + ah).contains(&y) {
                self.glide([ax + aw * 0.6, ay + ah * 0.6], ah, &t.name)?;
            }
        }
        for _ in 0..ROUNDS {
            let [_, y, _, th] = t.at;
            let goal = if th > ah * 0.7 {
                ay + ah * 0.1
            } else {
                ay + ah * 0.46 - th / 2.0
            };
            let far = y - goal;
            if far.abs() < 6.0 {
                break;
            }
            for d in hand::scroll(far) {
                self.stage.wheel(self.at, d)?;
                self.pass()?;
            }
            // What came under the resting pointer only notices it when it is told again.
            self.stage.touch(self.at, Touch::Move)?;
            self.settle(1.0)?;
            t = self.now(&t)?;
            // The end of the page.
            if (t.at[1] - y).abs() < 1.0 {
                break;
            }
        }
        if t.shown([w, h]) <= 0.02 {
            return Err(format!(
                "\"{}\" cannot be brought into the picture.",
                t.name
            ));
        }
        let moved = [t.at[0] - f.thing.at[0], t.at[1] - f.thing.at[1]];
        let at = f.at.map(|p| [p[0] + moved[0], p[1] + moved[1]]);
        Ok(Found { thing: t, at })
    }

    // The point the hand goes to, one where the thing is not covered.
    pub(super) fn aim(&mut self, f: &Found, seed: &str) -> Result<[f32; 2], String> {
        if let Some(at) = f.at {
            return Ok(at);
        }
        let [w, h] = self.stage.size();
        let [x, y, tw, th] = f.thing.at;
        // Only what can be seen of it.
        let (l, t) = (x.max(0.0), y.max(0.0));
        let seen = [l, t, (x + tw).min(w) - l, (y + th).min(h) - t];
        let part = |k: [f32; 2]| [seen[0] + seen[2] * k[0], seen[1] + seen[3] * k[1]];
        let tries = [
            hand::land(seen, seed),
            part([0.5, 0.5]),
            part([0.2, 0.5]),
            part([0.8, 0.5]),
            part([0.5, 0.15]),
            part([0.5, 0.85]),
        ];
        for at in tries {
            if self.stage.reaches(f.thing.id, at)? {
                return Ok(at);
            }
        }
        let over = self
            .stage
            .under(tries[1])?
            .map(|t| t.name)
            .unwrap_or_default();
        Err(format!(
            "\"{}\" is covered by something else: \"{over}\".",
            f.thing.name
        ))
    }
}
