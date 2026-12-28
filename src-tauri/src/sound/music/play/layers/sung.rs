use super::{Player, ROLL};
use crate::sound::music::play::steps::beat_of;
use crate::sound::music::play::{Event, What};
use crate::sound::music::style::Role;
use crate::sound::music::theory::tune::Singer;

impl Player<'_> {
    fn singer(&self) -> Singer {
        Singer {
            key: self.score.key,
            low: self.layer.choir.low,
            high: self.layer.choir.high,
        }
    }

    pub fn tune(&mut self, rhythms: &[&str]) {
        let singer = self.singer();
        let n = self.way.bars.len();
        let mut i = 0;
        while i < n {
            let long = (i..n).take_while(|k| self.plays(*k)).count();
            // INVARIANT: every stretch begins with the same seed, so the tune comes back as the same tune.
            let mut own = self.c.clone();
            for s in singer.tune(&self.score.chords[i..i + long], rhythms, &mut own) {
                let bar = &self.way.bars[i + s.bar];
                if s.beat < bar.beats - 0.01 {
                    self.sung = Some(s.note);
                    let step = (s.beat * 4.0).round() as usize;
                    let at = bar.time(beat_of(step, self.style.swing));
                    let secs = s.beats * bar.beat * 0.94;
                    self.out.push(Event {
                        at,
                        group: self.layer.group,
                        what: What::Note {
                            voice: self.layer.voice,
                            note: s.note,
                            secs,
                            open: bar.energy,
                        },
                        loud: s.loud,
                        db: self.layer.db,
                        pan: self.layer.pan,
                        take: step as u32 % 2,
                    });
                }
            }
            i += long.max(1);
        }
    }

    // The last chord, struck once by everybody who has played, and left to ring.
    pub fn home(&mut self, now: Option<&Vec<i32>>) {
        let bars = &self.way.bars;
        let near = bars.len().saturating_sub(8)..bars.len();
        let Some(open) = near
            .filter(|i| self.plays(*i))
            .map(|i| bars[i].energy)
            .last()
        else {
            return;
        };
        let ring = self.way.secs - self.way.end;
        let secs = if self.layer.voice.sings() {
            ring * 0.45
        } else {
            ring
        };
        let last = &self.score.last;
        let notes = match self.layer.role {
            Role::Tune(_) => match self.sung {
                Some(from) => vec![self.singer().rest(last, from)],
                None => return,
            },
            Role::Low => self.ground().pop().into_iter().collect(),
            _ => {
                let choir = self.layer.choir;
                choir.sing(
                    &self.score.last,
                    self.score.key.root,
                    now.map(Vec::as_slice),
                )
            }
        };
        for (k, n) in notes.iter().enumerate() {
            let at = self.way.end + if k == 0 { 0.0 } else { ROLL * 2.0 * k as f32 };
            self.note(at, *n, secs, 0.72, open * 0.8);
        }
    }
}
