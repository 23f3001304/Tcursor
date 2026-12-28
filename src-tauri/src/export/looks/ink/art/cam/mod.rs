mod way;

use super::draw::words::{face, font, said, wide};
use super::live::Live;
use super::places::{size, Frame, Places};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::edit::art::view::Stop;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::smooth;
use crate::export::looks::ink::free::act::ease::ease;
use crate::export::looks::ink::pen::turn::Turn;
use way::{between, Shot};

// The share of the picture that stays free on each side of a part.
const ROOM: f32 = 0.12;

// The camera that looks at a sheet, at one moment.
pub struct Cam {
    shot: Shot,
    page: f32,
}

// Quick to set off and slow to arrive.
fn glide(p: f32) -> f32 {
    let (a, b) = (p.powf(2.4), (1.0 - p).powf(3.6));
    a / (a + b).max(1e-9)
}

// Words are measured here: the camera would see at once that a guess is wrong.
fn measured(p: &Part, l: &Live, at: Frame) -> Frame {
    if p.kind != Kind::Words || p.w.is_some() {
        return at;
    }
    let size = size(p, l);
    let style = face(font(l, &p.font), p.weight.unwrap_or(650), size);
    let w = wide(&said(&p.text, l), style, size);
    let x = match p.side.unwrap_or(Side::Middle) {
        Side::Left => at[0],
        Side::Middle => at[0] + at[2] / 2.0 - w / 2.0,
        Side::Right => at[0] + at[2] - w,
    };
    [x, at[1], w, at[3]]
}

fn aimed(s: &Stop, l: &Live, places: &Places, page: [f32; 2]) -> Shot {
    let part = places.get(&s.to).filter(|_| !s.to.is_empty());
    let (at, room) = match (s.on, part) {
        (_, Some((p, at, _))) => (measured(p, l, *at), ROOM),
        (Some(on), _) => (on, 0.0),
        _ => ([0.0, 0.0, l.art.size[0], l.art.size[1]], 0.0),
    };
    let room = (1.0 - 2.0 * s.room.unwrap_or(room)).max(0.05);
    let [x, y, w, h] = at;
    let wide = (w.max(h * page[0] / page[1]) / room).max(1.0);
    Shot {
        mid: [x + w / 2.0, y + h / 2.0],
        wide: wide * (-s.drift * (l.t - s.at).max(0.0)).exp(),
        turn: s.turn,
        tip: s.tip,
        flip: s.flip,
    }
}

impl Cam {
    // INVARIANT: every stop is looked at as it is now, also the ones already left, so that a drift goes on while the
    // camera leaves and nothing stops with a jerk.
    pub fn of(l: &Live, places: &Places, page: [f32; 2]) -> Option<Cam> {
        let (first, more) = l.art.view.split_first()?;
        let mut shot = aimed(first, l, places, page);
        for s in more.iter().take_while(|s| s.at <= l.t) {
            let p = match s.secs > 0.0 {
                true => ((l.t - s.at) / s.secs).clamp(0.0, 1.0),
                false => 1.0,
            };
            let q = s.ease.map_or_else(|| glide(p), |e| ease(e, p));
            let next = aimed(s, l, places, page);
            shot = if p >= 1.0 {
                next
            } else {
                between(&shot, &next, s.way, q)
            };
        }
        let page = page[0];
        Some(Cam { shot, page })
    }

    // How something so far above the sheet lies on the page, whose middle is at 0, 0, and how much of it is there:
    // it fades before it reaches the camera.
    pub fn on(&self, z: f32) -> Option<(Turn, f32)> {
        let (to, near) = self.shot.on(self.page, z)?;
        Some((to, smooth(near, 0.08, 0.3)))
    }
}

#[cfg(test)]
#[path = "cam_tests.rs"]
mod tests;
