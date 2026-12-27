use crate::export::looks::core::space::{clamp01, mix, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::atlas::spot::widest;
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::style;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::pen::paint::hex;
use crate::export::looks::ink::pen::write::Emoji;
use crate::export::looks::ink::pen::Pen;

pub fn tell(n: &Now) -> State {
    State {
        p: n.c.through(),
        ..State::default()
    }
}

// Where the ink is widest, so that we can fly through it: x, y and the room around it. Letters near the
// middle are preferred.
fn hole(b: &Block) -> [f32; 3] {
    let base = b.text.style.face().drop * b.size;
    let mut best = ([0.0, 0.0, b.size * 0.05], f32::MIN);
    for s in &b.spots {
        for i in b.text.letters[s.letter].signs.clone() {
            let sign = b.text.signs[i];
            let Some([x, y, r]) = widest(&sign.glyph).map(|v| v.map(|v| v * b.size)) else {
                continue;
            };
            let at = [s.x + sign.x * b.size + x, s.y + base + y];
            let worth = r - at[0].hypot(at[1]) * 0.004;
            if worth > best.1 {
                best = ([at[0], at[1], r], worth);
            }
        }
    }
    best.0
}

pub fn ink(pen: &mut Pen, n: &Now, st: &State) {
    let ([w, h], white, p) = (pen.page.size, hex(0xffffff), st.p);
    let room = Room {
        wide: pen.page.inner(),
        high: h * 0.6,
        rows: 4,
    };
    let b = pen.set(
        said(n, "text"),
        style(&n.o),
        340.0 + 180.0 * n.s,
        room,
        Align::Middle,
    );
    if p > 0.97 || b.empty() {
        pen.alpha = if b.empty() { smooth(p, 0.3, 0.7) } else { 1.0 };
        return pen.fill([0.0, 0.0, w, h], 0.0, white);
    }
    let [x, y, r] = hole(&b);
    let full = w.hypot(h) / 2.0 * 1.14;
    let z = if p < 0.36 {
        mix(0.92, 1.0, p / 0.36)
    } else {
        ((full / r).ln() * ((p - 0.36) / 0.60).powf(1.7)).exp()
    };
    let k = 1.0 - smooth(clamp01((p - 0.36) / 0.3), 0.0, 1.0);
    pen.alpha = smooth(p, 0.0, 0.22);
    pen.shift(w / 2.0 + x * k, h / 2.0 + y * k);
    pen.scale(z, z);
    // The sheet is only a hole here: what an emoji looks like inside does not matter.
    pen.emoji = Emoji::Shape;
    pen.write(&b, -x, -y, white);
}
