use super::Set;
use crate::edit::words::place::{Path, Spot};
use std::f32::consts::{PI, TAU};

// Where a point of the straight text comes to stand, and how far it is turned there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stand {
    pub at: [f32; 2],
    pub turn: f32,
}

const LEAST_BEND: f32 = 0.02;

pub fn stand(set: &Set, spot: &Spot, [x, y]: [f32; 2]) -> Stand {
    let straight = Stand {
        at: [x, y],
        turn: 0.0,
    };
    let bend = spot.bend;
    match spot.path {
        Path::Straight => straight,
        Path::Wave => {
            let (high, long) = (bend * 0.55 * set.size, 6.5 * set.size.max(1.0));
            let (s, c) = (x / long * TAU).sin_cos();
            Stand {
                at: [x, y + high * s],
                turn: (high * TAU / long * c).atan(),
            }
        }
        Path::Arc if bend.abs() < LEAST_BEND => straight,
        Path::Arc => {
            let round = bend.abs() * PI;
            let r = set.wide.max(1.0) / round;
            let high = r * (1.0 - (round / 2.0).cos());
            ring(x / r, y, r, bend > 0.0, |up| up * (r - high / 2.0))
        }
        Path::Circle => ring(x / radius(set), y, radius(set), bend >= 0.0, |_| 0.0),
    }
}

// The ring that the whole text goes around once, with a space where its ends meet.
pub fn radius(set: &Set) -> f32 {
    (set.wide + 0.35 * set.size).max(1.0) / TAU
}

// On a ring: `up` when the letters stand on it, else they hang inside and are read along its bottom.
fn ring(a: f32, y: f32, r: f32, up: bool, middle: impl Fn(f32) -> f32) -> Stand {
    let way = if up { 1.0 } else { -1.0 };
    let r = r - y * way;
    Stand {
        at: [r * a.sin(), middle(way) - way * r * a.cos()],
        turn: a * way,
    }
}

// How wide and how high the text is once it stands on its path.
pub fn size(set: &Set, spot: &Spot) -> [f32; 2] {
    let high = set.high;
    match spot.path {
        Path::Straight => [set.wide, high],
        Path::Wave => [set.wide, high + spot.bend.abs() * 1.1 * set.size],
        Path::Circle => [2.0 * radius(set) + high; 2],
        Path::Arc if spot.bend.abs() < LEAST_BEND => [set.wide, high],
        Path::Arc => {
            let round = spot.bend.abs() * PI;
            let r = set.wide / round;
            let half = (round / 2.0).min(PI / 2.0).sin() * (r + high / 2.0);
            [2.0 * half, r * (1.0 - (round / 2.0).cos()) + high]
        }
    }
}
