use super::super::live::Live;
use super::super::places::Frame;
use crate::edit::art::part::film::See;
use crate::edit::art::part::Part;
use crate::export::looks::core::space::within;

// Where a picture lies: the box that all of it would take, and the one in which it is seen.
pub struct Laid {
    pub all: Frame,
    pub seen: Frame,
    pub round: f32,
    // It ends at the edges of its box and not at its own outline.
    pub cut: bool,
}

impl Laid {
    pub fn edges(&self) -> [f32; 4] {
        let [x, y, w, h] = self.seen;
        [x, y, x + w, y + h]
    }

    // A box that is said in shares of the picture, as its four edges here, and only what can be seen of it.
    pub fn place(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        let ([ax, ay, aw, ah], [x0, y0, x1, y1]) = (self.all, self.edges());
        [
            (ax + x * aw).max(x0),
            (ay + y * ah).max(y0),
            (ax + (x + w) * aw).min(x1),
            (ay + (y + h) * ah).min(y1),
        ]
    }
}

// The box in the middle of `at` that something of this size takes: inside of it, or over all of it.
pub fn placed([w, h]: [f32; 2], [x, y, bw, bh]: Frame, over: bool) -> Frame {
    let [a, b] = [bw / w.max(1e-3), bh / h.max(1e-3)];
    let k = if over { a.max(b) } else { a.min(b) };
    [x + (bw - w * k) / 2.0, y + (bh - h * k) / 2.0, w * k, h * k]
}

// The part that is wanted lies whole in the box, as large as it can be there. No edge of the picture comes into the
// box, unless it is seen from further away than that.
fn closer(s: &See, l: &Live, [sw, sh]: [f32; 2], [x, y, w, h]: Frame) -> Frame {
    let (rw, rh) = (l.or(&s.w, 1.0).max(0.01), l.or(&s.h, 1.0).max(0.01));
    let mid = [l.or(&s.x, 0.0) + rw / 2.0, l.or(&s.y, 0.0) + rh / 2.0];
    let inside = (w / (rw * sw)).min(h / (rh * sh));
    let over = (w / sw).max(h / sh);
    let k = inside.max(over) * l.or(&s.zoom, 1.0);
    let side = |at: f32, room: f32, long: f32, mid: f32| {
        let long = long * k;
        let from = at + room / 2.0 - mid * long;
        match long >= room {
            true => (within(from, at + room - long, at), long),
            false => (at + (room - long) / 2.0, long),
        }
    };
    let ((ax, aw), (ay, ah)) = (side(x, w, sw, mid[0]), side(y, h, sh, mid[1]));
    [ax, ay, aw, ah]
}

// What a picture is by itself: its size, whether it has straight edges, and the part of it that is there at all.
pub struct Own {
    pub size: [f32; 2],
    pub whole: bool,
    pub around: Option<[f32; 4]>,
}

// The box of a whole picture whose part `around` takes this one.
fn beyond([x, y, w, h]: Frame, [ax, ay, aw, ah]: [f32; 4]) -> Frame {
    let (kw, kh) = (w / aw.max(1e-3), h / ah.max(1e-3));
    [x - ax * kw, y - ay * kh, kw, kh]
}

pub fn laid(p: &Part, l: &Live, own: &Own, at: Frame) -> Laid {
    let size = own.size.map(|v| v.max(1.0));
    let alone = own.around.filter(|_| p.shown.see.is_none());
    if let Some(around) = alone {
        let part = [size[0] * around[2], size[1] * around[3]];
        let seen = placed(part, at, p.clip);
        let seen_in = if p.clip { at } else { seen };
        return Laid {
            all: beyond(seen, around),
            seen: seen_in,
            round: l.round(p),
            cut: p.clip,
        };
    }
    let see = p.shown.see.as_ref();
    let part = see.is_some_and(|s| s.w.is_some() || s.h.is_some());
    let fit = placed(size, at, false);
    let seen = if p.clip || part { at } else { fit };
    let round = l.round(p).min(seen[2] / 2.0).min(seen[3] / 2.0);
    Laid {
        all: match see {
            Some(s) => closer(s, l, size, seen),
            None => placed(size, seen, true),
        },
        seen,
        round,
        cut: own.whole || p.clip || round > 0.0 || see.is_some() || p.shown.tube.is_some(),
    }
}

#[cfg(test)]
#[path = "laid_tests.rs"]
mod tests;
