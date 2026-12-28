use super::live::Live;
use super::part::sheet;
use super::places::Frame;
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::Art;
use crate::export::looks::ink::pen::Pen;
use crate::shelf::{self, BEYOND};

// Drawings may hold drawings, but none may hold itself.
pub const DEEP: u8 = 4;

// The box in the middle of `at` that something of this size takes: inside of it, or over all of it.
pub fn placed([w, h]: [f32; 2], [x, y, bw, bh]: Frame, over: bool) -> Frame {
    let [a, b] = [bw / w.max(1e-3), bh / h.max(1e-3)];
    let k = if over { a.max(b) } else { a.min(b) };
    [x + (bw - w * k) / 2.0, y + (bh - h * k) / 2.0, w * k, h * k]
}

// A drawing from the shelf plays from the moment at which its part comes.
fn inner(pen: &mut Pen, art: &Art, l: &Live, on: Frame, t: f32) {
    let k = on[2] / art.size[0].max(1.0);
    let own = Live {
        deep: l.deep + 1,
        ..Live::of(art, t, l.len - l.t + t)
    };
    let stays = Move {
        how: How::None,
        ..Move::default()
    };
    pen.apart(|pen| {
        pen.shift(on[0], on[1]);
        pen.scale(k, k);
        sheet(pen, &own, art.come.as_ref(), &stays);
    });
}

// Something from the shelf. `t` is the second of its movement. If it is gone, its place stays empty.
pub fn picture(pen: &mut Pen, p: &Part, l: &Live, at: Frame, t: f32) {
    let t = l.or(&p.play, t);
    if let Some(art) = shelf::drawing(&p.asset).filter(|_| l.deep < DEEP) {
        return inner(pen, &art, l, placed(art.size, at, p.clip), t);
    }
    let Some((nth, image)) = shelf::image(&p.asset, t) else {
        return;
    };
    let on = placed(image.size.map(|v| v as f32), at, p.clip);
    let [x, y, w, h] = if p.clip { at } else { on };
    let round = l.or(&p.round, 0.0).min(w / 2.0).min(h / 2.0);
    let cut = p.clip || round > 0.0;
    let long = w.max(h);
    if p.shade > 0.0 && cut {
        let by = (w.min(h) * 0.16).clamp(12.0, 60.0);
        pen.shade([x, y, x + w, y + h], round, by, by * 0.5, 0.36 * p.shade);
    } else if p.shade > 0.0 {
        if let Some(dark) = shelf::shadow(&p.asset, nth, &image) {
            let room = long * BEYOND;
            let down = long * 0.05;
            let on = [x - room, y - room + down, w + 2.0 * room, h + 2.0 * room];
            pen.image(
                &format!("{}/{nth}/shadow", p.asset),
                dark,
                on,
                0.42 * p.shade * pen.darkness(),
            );
        }
    }
    pen.apart(|pen| {
        if cut {
            pen.also([x, y, x + w, y + h], round);
        }
        pen.image(&format!("{}/{nth}", p.asset), image, on, 1.0);
    });
}
