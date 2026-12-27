use crate::ai::director::draft::time::{say, Clock};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::tools::screen::say_thing;
use crate::ai::screen::shots::framing::Shot;
use crate::edit::model::Zoom;

// What touches is one camera that travels, see `CameraSim`.
const TOUCH_MS: u32 = 120;
const REST_MS: u32 = 700;
// Longer than this one framing is a still picture.
const LONG_MS: u32 = 9_000;
// How much of a change has to be in the picture while it happens.
const SEEN: f32 = 0.55;

fn rest(z: &Zoom) -> (u32, u32) {
    let end = z.end_ms.saturating_sub(z.zoom_out_ms);
    ((z.start_ms + z.zoom_in_ms).min(end), end)
}

// Zooms in the order of time, each with the start of the next one.
pub fn restless(zooms: &[Zoom], clock: &Clock) -> Vec<String> {
    let mut all: Vec<&Zoom> = zooms.iter().collect();
    all.sort_by_key(|z| z.start_ms);
    let short = |p: &&[&Zoom]| {
        let gap = p[1].start_ms.saturating_sub(p[0].end_ms);
        gap > TOUCH_MS && clock.shown_ms(p[0].end_ms, p[1].start_ms) < REST_MS
    };
    let say = |p: &[&Zoom]| {
        format!(
            "{} goes back out and {} goes in again at once. Let {0} end where {1} begins, and the camera travels there directly, or leave a second between.",
            p[0].id, p[1].id
        )
    };
    all.windows(2).filter(short).map(say).collect()
}

pub fn cut_in_half(shots: &[(Zoom, Shot)]) -> Vec<String> {
    let through = shots.iter().filter_map(|(z, s)| {
        let first = s.cuts.first()?;
        Some(format!(
            "{} cuts through {}. Give it \"on\" with the box of what matters, and the framing keeps clear of it.",
            z.id,
            say_thing(first)
        ))
    });
    through.collect()
}

pub fn long(zooms: &[Zoom], clock: &Clock) -> Vec<String> {
    let still = zooms.iter().filter_map(|z| {
        let shown = clock.shown_ms(z.start_ms, z.end_ms);
        (shown > LONG_MS).then(|| {
            format!(
                "{} stays on one framing for {} s. Travel on to the next thing with a second zoom that starts where this one ends, or go wide.",
                z.id,
                say(shown)
            )
        })
    });
    still.collect()
}

// Clicks that the picture does not show, and pages that change out of sight.
pub fn missed(w: &mut Workspace, shots: &[(Zoom, Shot)]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, c) in w.take.clicks().iter().enumerate() {
        let on = shots
            .iter()
            .filter(|(z, _)| (z.start_ms..=z.end_ms).contains(&c.t_ms))
            .max_by_key(|(z, _)| z.layer);
        let Some((z, s)) = on else { continue };
        let at = say(c.t_ms);
        let (from, to) = rest(z);
        if c.t_ms < from && c.t_ms > z.start_ms + z.zoom_in_ms / 4 {
            out.push(format!(
                "{} is still on its way when the click at {at} comes. Start it {} s earlier.",
                z.id,
                say(from - c.t_ms + 300)
            ));
        } else if (from..=to).contains(&c.t_ms) && !s.sees.has(c.x, c.y) {
            out.push(format!(
                "The click at {at} happens outside of what {} shows. End it before, or go to the place of the click.",
                z.id
            ));
        }
        let Some(h) = w.happening(i).filter(|h| h.done <= to) else {
            continue;
        };
        let all: f32 = h.changed.iter().map(|t| t.at.size()).sum();
        let seen: f32 = h.changed.iter().map(|t| t.at.meet(&s.sees).size()).sum();
        if h.new_page() && seen < SEEN * all {
            out.push(format!(
                "At {at} most of the page changes, but {} shows only a part of it. Be wide by then.",
                z.id
            ));
        }
    }
    out
}
