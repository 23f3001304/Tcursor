use crate::export::looks::core::space::{clamp01, mix, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::{plain, said};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::{Style, Text};
use crate::export::looks::ink::pen::paint::{hex, Paint, Rgb, PAPER};
use crate::export::looks::ink::pen::shapes::sized;
use crate::export::looks::ink::pen::{Pen, FILL};

const HERE: Style = plain(680, -0.01, 1.16);
const LATER: Style = plain(480, -0.01, 1.16);
const QUIET: Rgb = hex(0xaebad0);
const BAR: Rgb = hex(0x0e182c);
const GAP: f32 = 16.0;
// Names smaller than this get a second line.
const SMALL: f32 = 26.0;

pub fn tell(n: &Now) -> State {
    let e = n.c.hold(0.1, 0.9, 6.2, 6.9);
    // An upright page has room enough for the bar beside the window.
    let free = n.room[3] - n.win[1];
    let tight = free < 0.14 * (n.room[3] - n.room[1]);
    let way = if n.o.is("place", "top") { 1.0 } else { -1.0 };
    let pose = Pose {
        grow: mix(1.0, 0.93, e),
        y: 26.0 * way * e,
        ..FLAT
    };
    State {
        pose: tight.then_some(pose),
        ..State::default()
    }
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let names = ["c1", "c2", "c3"].map(|key| said(n, key));
    let names: Vec<&str> = names.into_iter().filter(|c| !c.is_empty()).collect();
    let Some(tone) = n.o.colour("colour").filter(|_| !names.is_empty()) else {
        return;
    };
    let ([w, h], top) = (pen.page.size, n.o.is("place", "top"));
    let (k, count) = (0.8 + 0.35 * n.s, names.len() as f32);
    let margin = if pen.page.wide() { w * 0.05 } else { 40.0 };
    let part = (w - 2.0 * margin - 48.0 - GAP * (count - 1.0)) / count;
    let size = fit(&names, 30.0 * k, part);
    let mut set = |s: Style| -> Vec<Block> {
        let one = names
            .iter()
            .map(|c| pen.lines(c, s, size, part, Align::Left));
        one.collect()
    };
    let (here, later) = (set(HERE), set(LATER));
    let words = here.iter().map(|b| b.high).fold(0.0, f32::max);
    let high = words + 58.0 * k;
    let e = n.c.hold(0.1, 0.8, 6.3, 6.9);
    let y = match top {
        true => 28.0 - (1.0 - e) * 150.0,
        false => h - 28.0 - high + (1.0 - e) * 150.0,
    };
    let bar = sized(margin, y, w - 2.0 * margin, high);
    pen.alpha = (e * 2.0).min(1.0);
    pen.shade(bar, 22.0, 24.0, 18.0, 0.27);
    pen.fill(bar, 22.0, Paint::from(BAR).thin(0.9));
    let now = n.c.part() * count;
    for (i, (here, later)) in here.iter().zip(&later).enumerate() {
        let x = margin + 24.0 + i as f32 * (part + GAP);
        // The name gets bold and bright when its part begins, and calm again when it is over.
        let on = clamp01((now - i as f32) * 12.0).min(clamp01((i as f32 + 1.0 - now) * 12.0));
        let on = if i as f32 + 1.0 >= count && now > i as f32 + 0.5 {
            1.0
        } else {
            on
        };
        let on = if i == 0 && now < 0.5 { 1.0 } else { on };
        let mid = y + 16.0 * k + words - here.high / 2.0;
        pen.some(
            later,
            0..later.spots.len(),
            x,
            mid,
            FILL,
            Paint::from(QUIET).thin(1.0 - on),
        );
        pen.some(
            here,
            0..here.spots.len(),
            x,
            mid,
            FILL,
            Paint::from(PAPER).thin(on),
        );
        let line = y + high - 28.0 * k;
        pen.fill(sized(x, line, part, 8.0), 4.0, Paint::from(PAPER).thin(0.2));
        let p = clamp01(now - i as f32);
        pen.fill(sized(x, line, part * p, 8.0), 4.0, tone);
    }
}

// One size for all names. Long ones get smaller, but not too small: then they take more lines.
fn fit(names: &[&str], size: f32, wide: f32) -> f32 {
    let room = |rows: usize| Room {
        wide: wide - 12.0,
        high: 1e6,
        rows,
    };
    let least = |rows: usize, size: f32| {
        let one = names
            .iter()
            .map(|c| Block::fit(Text::new(HERE, c), size, room(rows), Align::Left));
        one.map(|b| b.size).fold(size, f32::min)
    };
    match least(1, size) {
        one if one < SMALL => least(9, SMALL),
        one => one,
    }
}
