use crate::events::model::{EventKind, MouseEvent};

pub const REST_MS: u32 = 120;

const LEAD_MS: u32 = 16;

#[derive(Clone, Copy, Debug)]
pub(super) struct Pt {
    pub t: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Seg {
    pub t0: u32,
    pub t1: u32,
    pub i0: usize,
    pub i1: usize,
    pub rest: bool,
}

pub(super) fn dist(a: Pt, b: Pt) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

pub(super) fn anchors(events: &[&MouseEvent]) -> Vec<Option<usize>> {
    let ends = |i: usize| {
        events[i + 1..]
            .iter()
            .position(|e| e.kind != EventKind::Move && e.button == events[i].button)
            .map(|k| i + 1 + k)
            .filter(|&j| events[j].kind == EventKind::Up)
            .unwrap_or(i)
    };
    (0..events.len())
        .map(|i| (events[i].kind == EventKind::Down).then(|| ends(i)))
        .collect()
}

pub(super) fn segment(pts: &[Pt], until: &[Option<usize>], r: f32) -> Vec<Seg> {
    let n = pts.len();
    let mut rests: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        let (mut j, mut held, mut anchored) = (i, i, false);
        loop {
            if let Some(up) = until[j] {
                (held, anchored) = (held.max(up), true);
            }
            if j + 1 >= n || (j >= held && dist(pts[j + 1], pts[i]) > r) {
                break;
            }
            j += 1;
        }
        let end_t = if j + 1 < n { pts[j + 1].t } else { pts[j].t };
        if end_t - pts[i].t >= REST_MS || anchored {
            rests.push((i, j));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    let mut segs: Vec<Seg> = Vec::new();
    let mut prev: Option<(usize, usize)> = None;
    let push_move = |segs: &mut Vec<Seg>, i0: usize, i1: usize, t0: u32| {
        if i1 > i0 {
            segs.push(Seg {
                t0,
                t1: pts[i1].t,
                i0,
                i1,
                rest: false,
            });
        }
    };
    for &(a, b) in &rests {
        match prev {
            None => push_move(&mut segs, 0, a, pts[0].t),
            Some((_, pb)) => push_move(&mut segs, pb, a, move_start(pts, pb)),
        }
        segs.push(Seg {
            t0: pts[a].t,
            t1: u32::MAX,
            i0: a,
            i1: b,
            rest: true,
        });
        prev = Some((a, b));
    }
    match prev {
        None => {
            if n > 0 {
                push_move(&mut segs, 0, n - 1, pts[0].t)
            }
        }
        Some((_, pb)) => push_move(&mut segs, pb, n - 1, move_start(pts, pb)),
    }
    for k in 0..segs.len() {
        if segs[k].rest {
            segs[k].t1 = segs.get(k + 1).map_or(u32::MAX, |m| m.t0);
        }
    }
    segs
}

fn move_start(pts: &[Pt], pb: usize) -> u32 {
    let next = pts.get(pb + 1).map_or(pts[pb].t, |p| p.t);
    next - (next - pts[pb].t).min(LEAD_MS)
}
