use super::title::{BIG, LINE};
use crate::export::looks::core::space::{mix, over, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::{inside, up};
use crate::export::looks::ink::kit::{plain, said};
use crate::export::looks::ink::letters::block::{Align, Room};
use crate::export::looks::ink::pen::paint::{on, PAPER};
use crate::export::looks::ink::pen::shapes::about;
use crate::export::looks::ink::pen::Pen;

pub fn tell(n: &Now) -> State {
    let e = n.c.hold(0.2, 1.3, 4.7, 5.4);
    State {
        blur: 0.026 * e * (0.4 + n.s),
        b: 0.75 * e,
        pose: Some(Pose {
            grow: mix(1.0, 0.86, e),
            ..FLAT
        }),
        ..State::default()
    }
}

// The name, one line and a link, as one group in the middle. What is empty leaves no hole.
pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let ([w, h], c) = (pen.page.size, &n.c);
    let page = n.o.is("look", "full-colour");
    let ink = if page { on(tone) } else { PAPER };
    if page {
        let r = w.hypot(h) / 2.0 * 1.01 * c.smooth(0.2, 1.1) * (1.0 - c.smooth(4.8, 5.4));
        pen.dot([w / 2.0, h / 2.0], r, tone);
    }
    let name = pen.page.room(0.42, 3);
    let name = pen.set(said(n, "name"), BIG, 190.0, name, Align::Middle);
    let line = pen.page.room(0.2, 3);
    let line = pen.set(said(n, "line"), LINE, 52.0, line, Align::Middle);
    let link = Room {
        wide: pen.page.inner() - 104.0,
        high: 60.0,
        rows: 1,
    };
    let link = pen.set(
        said(n, "link"),
        plain(640, -0.012, 1.2),
        42.0,
        link,
        Align::Middle,
    );
    let parts = [
        (name.empty(), 0.0, name.high),
        (line.empty(), 14.0, line.high),
        (link.empty(), 48.0, 92.0),
    ];
    let mut y = 0.0;
    let mut mids = [0.0; 3];
    for (mid, (none, gap, high)) in mids.iter_mut().zip(parts) {
        if !none {
            y += if y > 0.0 { gap } else { 0.0 };
            *mid = y + high / 2.0;
            y += high;
        }
    }
    let at = mids.map(|m| [w / 2.0, (h - y) / 2.0 + m]);
    let e = |d: f32| c.smooth(0.7 + d, 1.4 + d) * (1.0 - c.smooth(4.6, 5.0));
    up(pen, &name, at[0], ink, |i| e(i as f32 * 0.08));
    up(pen, &line, at[1], ink, |i| e(0.15 + i as f32 * 0.06));
    if link.empty() {
        return;
    }
    let p = over(c.smooth(1.2, 1.9), 1.4) * (1.0 - c.smooth(4.5, 4.9));
    let fill = if page { ink } else { tone };
    let pill = about(at[2], (link.wide + 104.0) * p, 92.0 * p.min(1.0));
    pen.card(pill, 46.0, fill, 0.7 * p.clamp(0.0, 1.0));
    let e = c.smooth(1.5, 2.0) * (1.0 - c.smooth(4.4, 4.7));
    let c = if page { tone } else { on(tone) };
    inside(pen, &link, at[2], c, |_| e, pill);
}
