use super::clicks::Click;
use super::told::Moment;
use crate::export::looks::core::space::P2;
use crate::export::looks::core::state::Hit;
use crate::export::looks::core::units::Units;

pub const HIT_SECS: f32 = 2.6;
const HITS: usize = 4;

pub(super) fn speed(m: &Moment, u: &Units) -> P2 {
    let Some((_, was)) = m.was else {
        return [0.0; 2];
    };
    let secs = m.dt.max(0.001) * u.k;
    [(m.cur.x - was.x) / secs, (m.cur.y - was.y) / secs]
}

pub(super) fn hits(m: &Moment, u: &Units, from: f32) -> Vec<Hit> {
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

pub(super) fn clicks(m: &Moment, u: &Units, from: f32) -> Vec<Hit> {
    let now = m.out_ms as f32 / 1000.0;
    let hit = |c: &Click| Hit {
        at: m.unit_of(u, c.at),
        age: now - c.out_ms as f32 / 1000.0,
    };
    let all = m.clicks.iter().map(hit);
    all.filter(|h| (0.0..=now - from).contains(&h.age))
        .collect()
}

pub(super) fn room(m: &Moment, u: &Units) -> [f32; 4] {
    let far = [m.out.0 as f32, m.out.1 as f32];
    let (a, b) = (u.from_px([0.0, 0.0]), u.from_px(far));
    [a[0], a[1], b[0], b[1]]
}
