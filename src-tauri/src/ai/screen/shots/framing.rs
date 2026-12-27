use crate::ai::screen::{Area, Sort, Thing, ALL};

// No closer than this: beyond it a recording is only blown up.
pub const CLOSEST: f32 = 2.3;
// The same for a single line or number that has to fill the picture.
pub const TIGHT: f32 = 3.4;
// Below this a zoom is a twitch. The whole picture shows the thing as well.
pub const LEAST: f32 = 1.18;
const ROOM: f32 = 0.09;
// A thing this near to the edge of the picture counts as cut.
const EDGE: f32 = 0.01;
// And this far beside the edge it counts as out of the picture.
const OUTSIDE: f32 = 0.005;
const NOTICED: f32 = 0.6;
// Up to this size a thing is one that somebody uses, such as a button or a row.
const SMALL: f32 = 0.06;
const SCALES: usize = 24;
// How much closer than asked it may go, and down to which part of that, to keep the edge clean.
const CLOSER: f32 = 1.08;
const WIDER: f32 = 0.55;
const SHIFTS: i32 = 8;
// Empty ground beside the window is worse than a thing that is a little off the middle.
const GROUND: f32 = 1.4;
const NEARLY: f32 = 0.72;
const BESIDE: f32 = 3.2;
// Nobody sees that a dialog is off the middle by less than this part of the picture.
const UNSEEN: f32 = 0.03;
const DIALOG: std::ops::Range<f32> = 0.04..0.35;

// What one zoom shows once it has arrived.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    // Where the camera looks, on the recorded picture.
    pub at: [f32; 2],
    pub scale: f32,
    pub sees: Area,
    // The words and small things that its edge runs through, worst first, and side bars of which only a strip
    // is left. The edge of a chart or a page may well lie outside.
    pub cuts: Vec<Thing>,
}

pub fn into(a: &Area, window: &Area) -> Area {
    Area::of([
        window.x + a.x * window.w,
        window.y + a.y * window.h,
        a.w * window.w,
        a.h * window.h,
    ])
}

fn back(a: &Area, window: &Area) -> Area {
    let (w, h) = (window.w.max(1e-4), window.h.max(1e-4));
    Area::of([(a.x - window.x) / w, (a.y - window.y) / h, a.w / w, a.h / h])
}

fn seen(x: f32, y: f32, scale: f32) -> Area {
    let half = 0.5 / scale.max(1.0);
    let (x, y) = (x.clamp(half, 1.0 - half), y.clamp(half, 1.0 - half));
    Area::to(x - half, y - half, x + half, y + half)
}

fn smooth(v: f32, from: f32, to: f32) -> f32 {
    let p = ((v - from) / (to - from)).clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

// How badly the edge of the picture runs through a thing, from 0 to 1.
fn cut(t: &Thing, sees: &Area) -> f32 {
    let inner = sees.grown(-EDGE);
    let share = t.at.inside(&inner);
    if share > 0.995 || t.at.inside(&sees.grown(OUTSIDE)) <= 0.0 {
        return 0.0;
    }
    // A part that reaches around everything is the ground of the picture, not a thing in it.
    if sees.meet(&ALL).inside(&t.at) > 0.8 {
        return 0.0;
    }
    // How far it reaches in from the side that cuts it. A scrap at the edge bothers nobody.
    let from_left = (sees.x > t.at.x) as u8 as f32 * (t.at.right() - sees.x) / sees.w;
    let from_right = (sees.right() < t.at.right()) as u8 as f32 * (sees.right() - t.at.x) / sees.w;
    let reach = smooth(from_left.max(from_right), 0.04, 0.25);
    let across = sees.y > t.at.y || sees.bottom() < t.at.bottom();
    let middle = 1.0 - (share - 0.5).abs();
    match t.sort {
        // A line of letters cut along its length cannot be read at all.
        Sort::Words if across => 0.8,
        // Half a large number is seen at once, however little of it is left.
        Sort::Words => 0.35 + 0.65 * reach.max(smooth(t.at.h / sees.h, 0.03, 0.07)),
        Sort::Panel if t.at.size() < SMALL => {
            0.9 * middle * (0.4 + 0.6 * reach.max(across as u8 as f32))
        }
        _ => 0.45 * middle,
    }
}

// A narrow slice of a side bar or of the next column. It belongs in the picture whole or not at all.
fn slice(t: &Thing, sees: &Area) -> bool {
    let part = t.at.meet(sees);
    let cut = t.at.x < sees.x || t.at.right() > sees.right();
    let narrow = (0.002..0.3).contains(&(part.w / sees.w));
    t.sort != Sort::Words && t.at.size() >= SMALL && cut && narrow && part.h > 0.5 * sees.h
}

fn worst(things: &[Thing], sees: &Area) -> Vec<Thing> {
    let mut all: Vec<(f32, &Thing)> = things.iter().map(|t| (cut(t, sees), t)).collect();
    all.retain(|c| c.0 >= NOTICED);
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().map(|c| c.1.clone()).collect()
}

// What a zoom to a place shows. `window` is where the recorded picture lies in the finished one.
pub fn shown(at: [f32; 2], scale: f32, window: &Area, things: &[Thing]) -> Shot {
    let p = into(&Area::of([at[0], at[1], 0.0, 0.0]), window);
    let sees = back(&seen(p.x, p.y, scale), window);
    let mut cuts = worst(things, &sees);
    let slices = things.iter().filter(|t| slice(t, &sees)).cloned();
    cuts.extend(slices.filter(|t| t.at.right() < sees.middle()[0] || t.at.x > sees.middle()[0]));
    Shot {
        at,
        scale,
        sees,
        cuts,
    }
}

// What a thing lies in, as far as it is no larger than a dialog. The middle of a wide chart or of a table is
// not where to look.
fn around(on: &Area, things: &[Thing]) -> Vec<Area> {
    let holds = |t: &&Thing| {
        t.sort != Sort::Words
            && on.inside(&t.at) > 0.95
            && t.at.size() > on.size()
            && t.at.size() < DIALOG.end
    };
    things.iter().filter(holds).map(|t| t.at).collect()
}

// The middle to look at in one direction: of the largest thing around that still fits.
fn middle(goal: (f32, f32), around: impl Iterator<Item = (f32, f32)>, size: f32) -> f32 {
    let fits = around.filter(|a| a.1 <= size * 0.97);
    let (from, long) = fits.fold(goal, |a, b| if b.1 > a.1 { b } else { a });
    from + long / 2.0
}

// How much worse a view is than one that is full of the window, by the empty ground in it. A thin strip of
// it looks like a mistake.
fn ground(sees: &Area) -> f32 {
    let empty = 1.0 - sees.meet(&ALL).size() / sees.size().max(1e-6);
    let sides = [
        -sees.x / sees.w,
        -sees.y / sees.h,
        (sees.right() - 1.0) / sees.w,
        (sees.bottom() - 1.0) / sees.h,
    ];
    let strip = sides.iter().any(|s| (-0.004..0.035).contains(s));
    GROUND * empty + if strip { 0.25 } else { 0.0 }
}

// The zoom that shows a part of the screen whole, with room around it, and runs through as little else as
// it can. It keeps to the middle of the dialog or the card that the part lies in. `None` when the part is
// so large that going closer gains nothing.
pub fn frame(on: &Area, window: &Area, things: &[Thing], closest: f32) -> Option<Shot> {
    let goal = into(on, window);
    let fits = |room: f32| {
        let k = 1.0 - 2.0 * room;
        (k / goal.w.max(1e-4)).min(k / goal.h.max(1e-4))
    };
    let most = fits(ROOM).min(closest);
    let limit = fits(ROOM).min(closest * CLOSER);
    if most < LEAST {
        return None;
    }
    let around = around(on, things);
    let lies: Vec<Area> = around.iter().map(|a| into(a, window)).collect();
    // Things that lie around or on what is shown are never in the way. What lies beside the dialog or the
    // card is of little matter.
    let near = around
        .iter()
        .copied()
        .reduce(|a, b| if b.size() < a.size() { b } else { a });
    let others: Vec<(f32, &Thing)> = things
        .iter()
        .filter(|t| on.inside(&t.at) < 0.8)
        .map(|t| {
            let beside = near.is_some_and(|n| t.at.inside(&n) < 0.5);
            (if beside { 0.4 } else { 1.0 }, t)
        })
        .collect();
    let mut best: Option<(f32, Shot)> = None;
    for i in 0..SCALES {
        let part = i as f32 / (SCALES - 1) as f32;
        let scale = limit + (most * WIDER - limit) * part;
        if scale < LEAST {
            break;
        }
        let size = 1.0 / scale;
        let gx = middle((goal.x, goal.w), lies.iter().map(|a| (a.x, a.w)), size);
        let gy = middle((goal.y, goal.h), lies.iter().map(|a| (a.y, a.h)), size);
        let reach = |part: f32| (size - part).max(0.0) / 2.0;
        let (sx, sy) = (reach(goal.w), reach(goal.h));
        let inner = goal.grown(ROOM * 0.4 * size).meet(&ALL);
        for (a, b) in (-SHIFTS..=SHIFTS).flat_map(|a| (-SHIFTS..=SHIFTS).map(move |b| (a, b))) {
            let (dx, dy) = (a as f32 / SHIFTS as f32 * sx, b as f32 / SHIFTS as f32 * sy);
            let view = seen(gx + dx, gy + dy, scale);
            if inner.inside(&view) < 0.999 {
                continue;
            }
            let sees = back(&view, window);
            let bad = others.iter().map(|(much, t)| much * cut(t, &sees));
            let (worst, sum) = bad.fold((0.0f32, 0.0), |(w, s), c| (w.max(c), s + c));
            let through = (0.45 * worst + 0.08 * (sum - worst)).min(0.7);
            let [vx, vy] = view.middle();
            let off = ((vx - gx) / size).hypot((vy - gy) / size);
            // A dialog that nearly fits is shown whole.
            let dialog = near.filter(|n| DIALOG.contains(&n.size()));
            let part = dialog.map_or(0.0, |n| n.inside(&sees.grown(-EDGE)));
            let shaved = if (NEARLY..0.995).contains(&part) {
                0.25
            } else {
                0.0
            };
            // A dialog belongs in the middle. Anything else may stand a little beside it.
            let aside = if part >= NEARLY {
                1.8 * (off - UNSEEN).max(0.0)
            } else {
                BESIDE * off * off
            };
            let beside = if others.iter().any(|(_, t)| slice(t, &sees)) {
                0.2
            } else {
                0.0
            };
            let cost = through
                + aside
                + 0.8 * (1.0 - scale / most).abs()
                + ground(&sees)
                + shaved
                + beside;
            if best.as_ref().is_none_or(|b| cost < b.0) {
                let at = back(&Area::of([vx, vy, 0.0, 0.0]), window);
                let shot = Shot {
                    at: [at.x.clamp(0.0, 1.0), at.y.clamp(0.0, 1.0)],
                    scale,
                    sees,
                    cuts: Vec::new(),
                };
                best = Some((cost, shot));
            }
        }
    }
    let mine: Vec<Thing> = others
        .into_iter()
        .filter(|o| o.0 == 1.0)
        .map(|o| o.1.clone())
        .collect();
    best.map(|(_, s)| Shot {
        cuts: worst(&mine, &s.sees),
        ..s
    })
}

#[cfg(test)]
#[path = "framing_tests.rs"]
mod tests;
