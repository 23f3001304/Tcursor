use super::super::live::come::{coming, leaving};
use super::super::live::Live;
use super::super::places::Frame;
use crate::edit::art::part::moves::{How, Move};
use crate::export::looks::core::space::turn;
use crate::export::looks::ink::pen::turn::{after, Turn};
use crate::export::looks::ink::pen::Pen;
use crate::export::looks::solid::Place;

// How far the eye is from the page, in its units: what leans towards it gets larger.
const EYE: f32 = 1900.0;
const FAR: f32 = 60.0;

// What coming in and leaving do to a part at this moment.
pub struct Moved {
    come: (How, f32, f32),
    go: (How, f32, f32),
    pub p: f32,
    pub even: f32,
    // It is there, or gone, from one frame to the next, and at this moment it is not there.
    pub cut: bool,
}

impl Moved {
    pub fn of(come: Option<&Move>, go: Option<&Move>, l: &Live, late: f32, soon: f32) -> Moved {
        let (p, even) = come.map_or((1.0, 1.0), |m| coming(m, l.t, late));
        let out = go.map_or(1.0, |m| leaving(m, l.len - l.t, soon));
        let how = |m: Option<&Move>| m.map_or(How::None, |m| m.how);
        let far = |m: Option<&Move>| m.and_then(|m| m.far).unwrap_or(FAR);
        let hard = |m: &&Move| m.how == How::None && m.at.secs > 0.0;
        let before = come.filter(hard).is_some_and(|m| l.t < m.at.secs + late);
        let past = go
            .filter(hard)
            .is_some_and(|m| l.len - l.t < m.at.secs + soon);
        Moved {
            come: (how(come), p, far(come)),
            go: (how(go), out, far(go)),
            p,
            even,
            cut: before || past,
        }
    }

    // How much of it has not left.
    pub fn leaves(&self) -> f32 {
        self.go.1
    }

    // It is moved from place to place by somebody else.
    pub fn led(&mut self) {
        for way in [&mut self.come, &mut self.go] {
            if way.0 == How::Carry {
                *way = (How::None, 1.0, 0.0);
            }
        }
    }

    // How much of its way in and out it has made.
    pub fn there(&self) -> f32 {
        self.come.1.clamp(0.0, 1.0) * self.go.1.clamp(0.0, 1.0)
    }

    pub fn drawn(&self) -> f32 {
        let of = |(how, p, _): (How, f32, f32)| if how == How::Draw { p } else { 1.0 };
        of(self.come) * of(self.go)
    }

    // How much of a text is typed. What is deleted goes from its end.
    pub fn typed(&self) -> f32 {
        let of = |(how, p, _): (How, f32, f32)| if how == How::Type { p } else { 1.0 };
        of(self.come).min(of(self.go))
    }

    // How blurred it still is, from 1 to 0, and whether it ever is.
    pub fn blur(&self) -> f32 {
        let of = |(how, p, _): (How, f32, f32)| match how {
            How::Soft => 1.0 - p.clamp(0.0, 1.0),
            _ => 0.0,
        };
        of(self.come).max(of(self.go))
    }

    pub fn blurs(&self) -> bool {
        [self.come.0, self.go.0].contains(&How::Soft)
    }

    // Whether it slides behind an edge, which must lie where the words really are.
    pub fn slides(&self) -> bool {
        [self.come, self.go]
            .iter()
            .any(|(how, p, _)| matches!(how, How::Rise | How::Wipe) && *p < 1.0)
    }

    // The same for what grows by itself: all of it is there soon, however long the growing takes.
    pub fn opened(&self) -> f32 {
        let of = |(how, _, _): (How, f32, f32), k: f32| match how {
            How::Draw => k.clamp(0.0, 1.0),
            _ => 1.0,
        };
        of(self.come, self.even * 6.0) * of(self.go, self.go.1 * 1.8)
    }

    pub fn apply(&self, pen: &mut Pen, at: Frame, mid: [f32; 2]) {
        for (nth, (how, p, far)) in [self.come, self.go].into_iter().enumerate() {
            if how == How::None || (p - 1.0).abs() < 1e-4 {
                continue;
            }
            let (q, side) = (1.0 - p, if nth == 0 { 1.0 } else { -1.0 });
            let clear = (p * 1.8).clamp(0.0, 1.0);
            let about = |pen: &mut Pen, m: Turn| {
                pen.shift(mid[0], mid[1]);
                pen.at = after(&pen.at, &m);
                pen.shift(-mid[0], -mid[1]);
            };
            let size = |k: f32| [k, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0];
            match how {
                How::None | How::Draw | How::Type => {}
                // Without a place to go on from it fades in.
                How::Fade | How::Carry => pen.alpha *= p.clamp(0.0, 1.0),
                How::Soft => pen.alpha *= p.clamp(0.0, 1.0).powi(2),
                How::Up => pen.shift(0.0, far * q * side),
                How::Down => pen.shift(0.0, -far * q * side),
                How::Left => pen.shift(far * q * side, 0.0),
                How::Right => pen.shift(-far * q * side, 0.0),
                How::Grow => about(pen, size(0.6 + 0.4 * p)),
                How::Pop => about(pen, size(p.max(0.0))),
                How::Spin => {
                    let (s, c) = (-1.9 * q * side).sin_cos();
                    let k = 0.4 + 0.6 * p;
                    about(pen, [c * k, s * k, -s * k, c * k, 0.0, 0.0, 0.0, 0.0]);
                }
                How::Flip => about(pen, leaned(-88.0 * q * side, 0.0, pen_size(at))),
                How::Wipe => {
                    let [x, y, w, h] = at;
                    let room = 40.0;
                    let on = match nth {
                        0 => [
                            x - room,
                            y - room,
                            x - room + (w + 2.0 * room) * p,
                            y + h + room,
                        ],
                        _ => [
                            x + w + room - (w + 2.0 * room) * p,
                            y - room,
                            x + w + room,
                            y + h + room,
                        ],
                    };
                    pen.also(on, 0.0);
                }
                How::Rise if p <= 0.0 => pen.alpha = 0.0,
                How::Rise => {
                    let [x, y, w, h] = at;
                    pen.also([x - w, y - 6.0, x + 2.0 * w, y + h + 6.0], 0.0);
                    pen.shift(0.0, (h + 12.0) * q * side);
                }
            }
            if !matches!(
                how,
                How::None
                    | How::Draw
                    | How::Type
                    | How::Fade
                    | How::Carry
                    | How::Soft
                    | How::Wipe
                    | How::Rise
                    | How::Pop
            ) {
                pen.alpha *= clear;
            }
        }
    }
}

impl Moved {
    // The same for a body, around its own middle with y up: where it stands, and how much of it is there. What
    // turns in the plane of the page on paper turns around the upright axis here.
    pub fn body(&self, [_, _, _, h]: Frame) -> (Place, f32) {
        let (mut all, mut seen) = (Place::STILL, 1.0);
        for (nth, (how, p, far)) in [self.come, self.go].into_iter().enumerate() {
            if (p - 1.0).abs() < 1e-4 {
                continue;
            }
            let (q, side) = (1.0 - p, if nth == 0 { 1.0 } else { -1.0 });
            let by = far * q * side;
            let size = |k: f32| Place::sized([k.max(1e-3); 3]);
            let on = match how {
                How::None | How::Draw => continue,
                How::Type => {
                    seen *= if p > 0.0 { 1.0 } else { 0.0 };
                    continue;
                }
                How::Fade | How::Soft | How::Wipe | How::Carry => {
                    seen *= p.clamp(0.0, 1.0);
                    continue;
                }
                How::Up => Place::at([0.0, -by, 0.0]),
                How::Down => Place::at([0.0, by, 0.0]),
                How::Left => Place::at([by, 0.0, 0.0]),
                How::Right => Place::at([-by, 0.0, 0.0]),
                How::Rise => Place::at([0.0, -(h + 12.0) * q * side, 0.0]),
                How::Grow => size(0.6 + 0.4 * p),
                How::Pop => size(p),
                How::Spin => {
                    Place::turned([0.0, -150.0 * q * side, 0.0]).after(&size(0.4 + 0.6 * p))
                }
                How::Flip => Place::turned([88.0 * q * side, 0.0, 0.0]),
            };
            all = all.after(&on);
            seen *= match how {
                How::Pop => (p * 50.0).clamp(0.0, 1.0),
                _ => (p * 1.8).clamp(0.0, 1.0),
            };
        }
        (all, seen)
    }
}

pub fn pen_size([_, _, w, h]: Frame) -> f32 {
    EYE.max(w.max(h) * 1.6)
}

// A lean over the top and around the side, seen from the front with some perspective.
pub fn leaned(tip: f32, flip: f32, eye: f32) -> Turn {
    let m = turn(tip, flip, 0.0);
    let at = |r: usize, c: usize| m[r][c] as f32;
    [
        at(0, 0),
        at(1, 0),
        at(0, 1),
        at(1, 1),
        0.0,
        0.0,
        at(2, 0) / eye,
        at(2, 1) / eye,
    ]
}
