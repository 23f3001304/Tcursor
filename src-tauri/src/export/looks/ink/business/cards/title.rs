use crate::export::looks::core::space::{mix, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::{from_right, up};
use crate::export::looks::ink::kit::{plain, said};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{on, PAPER};
use crate::export::looks::ink::pen::Pen;

pub const BIG: Style = plain(780, -0.03, 1.06);
pub const LINE: Style = plain(480, -0.012, 1.26);

pub fn tell(n: &Now) -> State {
    let e = n.c.hold(0.0, 0.5, 3.0, 4.3);
    State {
        blur: 0.022 * e * (0.4 + n.s),
        b: 0.72 * e,
        pose: Some(Pose {
            grow: mix(1.0, 0.9, e),
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let [w, h] = pen.page.size;
    let page = n.o.is("look", "full-colour");
    if page && n.c.t > 0.0 && n.c.t < 4.2 {
        let y = h * (1.0 - n.c.smooth(0.0, 0.55) - n.c.smooth(3.1, 4.2));
        pen.fill([0.0, y, w, y + h], 0.0, tone);
    }
    let left = n.o.is("look", "left");
    let align = if left { Align::Left } else { Align::Middle };
    let x = if left { pen.page.side() } else { w / 2.0 };
    let title = pen.page.room(0.5, 4);
    let title = pen.set(said(n, "title"), BIG, 150.0 + 90.0 * n.s, title, align);
    let sub = pen.page.room(0.24, 3);
    let sub = pen.set(said(n, "sub"), LINE, 52.0, sub, align);
    let gap = if title.empty() || sub.empty() {
        0.0
    } else {
        26.0
    };
    let top = (h - title.high - gap - sub.high) / 2.0;
    let c = if page { on(tone) } else { PAPER };
    let e =
        |d: f32| n.c.smooth(0.25 + d, 1.05 + d) * (1.0 - n.c.smooth(2.9 + d * 0.4, 3.5 + d * 0.4));
    let (column, back) = (title.wide.max(sub.wide), from_right(&[&title, &sub]));
    let nudge = title.size * if back { -0.035 } else { 0.035 };
    let (x, x_sub) = match left {
        true => (
            x + title.inset(column, back),
            x + nudge + sub.inset(column, back),
        ),
        false => (x, x),
    };
    up(pen, &title, [x, top + title.high / 2.0], c, |i| {
        e(i as f32 * 0.09)
    });
    let last = title.lines.len().saturating_sub(1) as f32 * 0.09;
    let y = top + title.high + gap + sub.high / 2.0;
    up(pen, &sub, [x_sub, y], c, |i| {
        e(0.18 + last + i as f32 * 0.06)
    });
}
