use super::clicks::Click;
use super::live::Live;
use crate::edit::captions::Caption;
use crate::export::coordmap::to_panel;
use crate::export::looks::catalog::Place;
use crate::export::looks::core::clock::Clock;
use crate::export::looks::core::opts::Opts;
use crate::export::looks::core::space::{mix, smooth, soft, P2};
use crate::export::looks::core::state::{Hit, Now, Spoken, State};
use crate::export::looks::core::units::Units;
use crate::export::scene::Scene;
use crate::export::types::{Camera, FramePoint};

pub const HIT_SECS: f32 = 2.6;
const HITS: usize = 4;
const TAKE_IN: f32 = 0.4;
const HAZE: f32 = 0.7;
const HAZY: [&str; 3] = ["business", "text", "letters"];
// What a free text can do to the picture at the most.
pub const DARKEST: f32 = 0.85;
pub const SOFTEST: f32 = 0.03;

// What the renderer knows about one output frame.
#[derive(Clone, Copy)]
pub struct Moment<'a> {
    pub out: (u32, u32),
    pub out_ms: u32,
    pub all_ms: u32,
    pub scene: &'a Scene,
    pub cam: Camera,
    pub cur: FramePoint,
    pub follow: FramePoint,
    pub was: Option<(Camera, FramePoint)>,
    pub dt: f32,
    pub screen: (u32, u32),
    pub clicks: &'a [Click],
    pub captions: &'a [Caption],
    pub webcam: bool,
}

impl Moment<'_> {
    pub fn units(&self) -> Units {
        Units::of(self.scene.screen.rect, self.scene.screen.radius, self.out)
    }

    fn unit_of(&self, u: &Units, at: FramePoint) -> P2 {
        let p = to_panel(at, self.scene.src, self.scene.screen.rect);
        u.from_px([p.x, p.y])
    }

    // A box as the project keeps it, a share of the recording, in window units: its four edges.
    fn part_of(&self, u: &Units, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        let (sw, sh) = (self.screen.0 as f32, self.screen.1 as f32);
        let at = |x: f32, y: f32| FramePoint {
            x: x * sw,
            y: y * sh,
        };
        let a = self.unit_of(u, at(x, y));
        let b = self.unit_of(u, at(x + w, y + h));
        [a[0], a[1], b[0], b[1]]
    }
}

// One live look with everything its story says about this moment.
pub struct Told<'a> {
    pub live: Live<'a>,
    pub o: Opts<'a>,
    pub state: State,
    pub hits: Vec<Hit>,
    clicks: Vec<Hit>,
    room: [f32; 4],
    units: Units,
    clock: Clock,
    pointer: P2,
    // How fast the pointer moves, in units a second.
    pub speed: P2,
    follow: P2,
    rect: Option<[f32; 4]>,
    parts: Vec<[f32; 4]>,
    words: Vec<Spoken>,
    // Which of the frame's stills are its own: the first one, and how many.
    pub stills: [usize; 2],
}

impl<'a> Told<'a> {
    pub fn of(live: Live<'a>, m: &Moment<'a>, units: Units) -> Told<'a> {
        let from = m.out_ms as f32 / 1000.0 - live.run;
        let look = live.look;
        let gear = live.gear;
        let spot = || {
            let secs = |c: &Click| c.out_ms as f32 / 1000.0 - from;
            let away = |c: &&Click| ((secs(c) - live.len / 2.0).abs() * 1000.0) as u64;
            let within = |c: &&Click| (0.0..=live.len).contains(&secs(c));
            let first = m.clicks.iter().find(within);
            first.or_else(|| m.clicks.iter().min_by_key(away))
        };
        let follow = match live.place() {
            Place::Point => spot().map(|c| m.unit_of(&units, c.at)),
            _ => Some(units.from_px([m.follow.x, m.follow.y])),
        };
        let mut told = Told {
            live,
            o: Opts::new(live.entry, &look.set),
            state: State::default(),
            hits: hits(m, &units, from),
            clicks: clicks(m, &units, from),
            room: room(m, &units),
            clock: Clock::new(live.run, live.len, gear.long, gear.mid),
            pointer: units.from_px([m.cur.x, m.cur.y]),
            speed: speed(m, &units),
            follow: follow.unwrap_or([units.win[0] / 2.0, units.win[1] / 2.0]),
            rect: look.rect.map(|r| m.part_of(&units, r)),
            parts: look.parts.iter().map(|&r| m.part_of(&units, r)).collect(),
            words: spoken(m.captions, from, live.len),
            stills: [0, 0],
            units,
        };
        told.state = (gear.tell)(&told.now());
        told.stands();
        if let Some(own) = told.state.hits.take() {
            told.hits = own;
        }
        told
    }

    // Ready-made words are moved, and the picture behind them does what the user wants instead of what the look
    // does by itself.
    fn stands(&mut self) {
        let s = self.live.look.stand;
        if self.hazes() {
            let [soft, dark] = self.haze();
            self.state.b = s.dark.map_or(self.state.b, |_| dark);
            self.state.blur = s.soft.map_or(self.state.blur, |_| soft);
        }
        if let Some(pose) = self.state.stand.as_mut() {
            let [l, t, r, b] = self.room;
            pose.x += s.at[0] * (r - l);
            pose.y += s.at[1] * (b - t);
            pose.rz += s.turn;
            pose.grow *= s.size;
        }
    }

    // Whether it blurs and darkens the picture behind its words by itself.
    pub fn hazes(&self) -> bool {
        HAZY.contains(&self.live.gear.fx) || HAZY.contains(&self.live.gear.mesh)
    }

    // How much of that the user wants: blur in picture heights, and dark.
    pub fn haze(&self) -> [f32; 2] {
        let s = self.live.look.stand;
        let e = smooth(self.live.edge(HAZE), 0.0, 1.0);
        [
            SOFTEST * s.soft.unwrap_or(0.0) * e,
            DARKEST * s.dark.unwrap_or(0.0) * e,
        ]
    }

    // How much of its words can be seen, and how bright they are.
    pub fn seen(&self) -> [f32; 2] {
        let s = &self.live.look.stand;
        let ink = self.live.look.words.as_ref().map(|w| &w.ink);
        ink.map_or([s.alpha, s.light], |i| [i.alpha, i.light])
    }

    pub fn now(&self) -> Now<'_> {
        Now {
            c: self.clock,
            s: self.live.look.strength,
            o: self.o,
            win: self.units.win,
            corner: self.units.corner,
            room: self.room,
            pointer: self.pointer,
            follow: self.follow,
            hits: &self.hits,
            clicks: &self.clicks,
            rect: self.rect,
            parts: &self.parts,
            words: &self.words,
            free: self.live.look.words.as_deref(),
        }
    }

    pub fn place(&self) -> Place {
        self.live.place()
    }

    // How much of the look shows. Stories come and go by themselves; this only keeps their ends clean.
    pub fn show(&self) -> f32 {
        // A written effect comes and goes in its own way.
        if self.live.look.made.is_some() && !self.is_shape() {
            return 1.0;
        }
        match self.place() {
            Place::Cut => 1.0,
            Place::Light => smooth(self.live.edge(0.5), 0.0, 1.0),
            Place::Click if !self.live.look.whole => {
                ((self.live.len - self.live.run) / 0.25).clamp(0.0, 1.0)
            }
            _ => self.live.edge(self.live.gear.join),
        }
    }

    // How far a window shape has taken over from what was there before it. That goes a little slower when
    // it takes in another shape, which until then stood free: `over` is how much there is of that one.
    pub fn takes(&self, over: f32) -> f32 {
        let own = self.live.edge(self.live.gear.join);
        mix(own, own.min(soft(self.live.edge(TAKE_IN))), over)
    }

    pub fn is_shape(&self) -> bool {
        let sheets = self.live.look.made.as_ref().is_none_or(|m| m.has_sheets());
        matches!(self.place(), Place::Depth | Place::Click)
            && !self.live.gear.mesh.is_empty()
            && sheets
    }

    // How far the window has left the wall: its shadow comes and goes with it.
    pub fn lifted(&self) -> f32 {
        smooth(self.live.edge(0.45), 0.0, 1.0)
    }
}

fn speed(m: &Moment, u: &Units) -> P2 {
    let Some((_, was)) = m.was else {
        return [0.0; 2];
    };
    let secs = m.dt.max(0.001) * u.k;
    [(m.cur.x - was.x) / secs, (m.cur.y - was.y) / secs]
}

fn hits(m: &Moment, u: &Units, from: f32) -> Vec<Hit> {
    let now = m.out_ms as f32 / 1000.0;
    let all = m.clicks.iter().rev().map(|c| (c, c.out_ms as f32 / 1000.0));
    all.filter(|&(_, t)| t <= now && t >= from && now - t < HIT_SECS)
        .take(HITS)
        .map(|(c, t)| Hit {
            at: m.unit_of(u, c.at),
            age: now - t,
        })
        .collect()
}

fn clicks(m: &Moment, u: &Units, from: f32) -> Vec<Hit> {
    let now = m.out_ms as f32 / 1000.0;
    let hit = |c: &Click| Hit {
        at: m.unit_of(u, c.at),
        age: now - c.out_ms as f32 / 1000.0,
    };
    let all = m.clicks.iter().map(hit);
    all.filter(|h| (0.0..=now - from).contains(&h.age))
        .collect()
}

fn room(m: &Moment, u: &Units) -> [f32; 4] {
    let far = [m.out.0 as f32, m.out.1 as f32];
    let (a, b) = (u.from_px([0.0, 0.0]), u.from_px(far));
    [a[0], a[1], b[0], b[1]]
}

// What is said during the block, word by word, in seconds from its start.
fn spoken(captions: &[Caption], from: f32, len: f32) -> Vec<Spoken> {
    let secs = |ms: u32| ms as f32 / 1000.0 - from;
    let of = |c: &Caption| -> Vec<Spoken> {
        if !c.words.is_empty() {
            let own = c.words.iter().map(|w| Spoken {
                text: w.text.trim().to_string(),
                from: secs(w.start_ms),
                to: secs(w.end_ms),
            });
            return own.collect();
        }
        let words: Vec<&str> = c.text.split_whitespace().collect();
        let (a, each) = (
            secs(c.start_ms),
            (c.end_ms.saturating_sub(c.start_ms)) as f32,
        );
        let each = each / 1000.0 / words.len().max(1) as f32;
        let even = words.iter().enumerate().map(|(i, w)| Spoken {
            text: w.to_string(),
            from: a + each * i as f32,
            to: a + each * (i + 1) as f32,
        });
        even.collect()
    };
    let on = |c: &&Caption| secs(c.end_ms) > 0.0 && secs(c.start_ms) < len;
    captions.iter().filter(on).flat_map(of).collect()
}

#[cfg(test)]
#[path = "told_tests.rs"]
mod tests;
