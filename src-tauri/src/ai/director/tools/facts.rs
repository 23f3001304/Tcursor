use super::screen::{place, say_thing};
use super::{Reply, Tool};
use crate::ai::context::moments::{Moment, What};
use crate::ai::context::thin;
use crate::ai::director::draft::time::{say, say_span};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{may, Kind};
use crate::ai::director::ops::read::Args;
use crate::ai::llm::budget::tokens;
use crate::ai::screen::shots::advice::{camera, Happening, Stay};
use crate::edit::clip::Clip;

// Room for about four hundred moments. A longer recording is told in rougher steps; asking for a
// part of it brings the details back.
const ROOM: u32 = 9_000;
// Each one is looked at four times, which takes about a third of a second.
const MOST_CLICKS: usize = 30;

pub const LOOK_AT_RECORDING: Tool = Tool {
    name: "look_at_recording",
    title: "Reading what happens in the recording",
    say: "The facts about the recording: length, size, webcam, sound, and in order every click with the thing it hit and what it changed on the screen, changes that come without a click, typing, stretches where nothing moves and nobody speaks (dead) or nothing moves but there is sound (still), and what is said if there are captions. At the end a quiet camera that fits all this, as a start for your own. Boxes are [x, y, width, height] from 0 to 1, with 0, 0 at the top left. Call this first. For a long recording ask for a part to see it in detail.",
    timed: true,
    fields: &[may("from", Kind::At, ""), may("to", Kind::At, "")],
    run: look,
};

fn shape(w: u32, h: u32) -> &'static str {
    if w * 10 > h * 11 {
        "wide"
    } else if h * 10 > w * 11 {
        "upright"
    } else {
        "square"
    }
}

fn head(w: &Workspace) -> String {
    let screen = &w.take.log.screen;
    let sound = match &w.take.silence {
        None => "No sound was recorded.",
        Some(_) if w.draft.captions.is_empty() => "Sound was recorded, but there are no captions, so what is said is not known. Do not guess it.",
        Some(_) => "Sound was recorded and has captions.",
    };
    let webcam = if w.has_webcam {
        "With a webcam."
    } else {
        "No webcam."
    };
    format!(
        "Length {} s. Screen {} x {}, {}. {webcam} {sound}\n{} clicks.",
        say(w.take.dur_ms),
        screen.w,
        screen.h,
        shape(screen.w, screen.h),
        w.take.clicks().len(),
    )
}

// What a click hit and what came of it.
fn came(h: &Happening) -> String {
    let on = h.on.as_ref().map_or("nothing clear".into(), say_thing);
    let late = say(h.done.saturating_sub(h.at));
    let mut out = on;
    out += &match h.changed.as_slice() {
        [] => ". Nothing else changes".to_string(),
        all => {
            let first = if h.new_page() {
                format!(". Most of the page changes within {late} s: ")
            } else {
                format!(". Within {late} s this changes: ")
            };
            let all: Vec<String> = all.iter().map(say_thing).collect();
            first + &all.join("; ")
        }
    };
    out
}

fn line(m: &Moment, told: &[Happening]) -> String {
    let when = if m.from == m.to {
        say(m.from)
    } else {
        say_span(m.from, m.to)
    };
    let what = match &m.what {
        What::Clicks(at) => match at.as_slice() {
            [(x, y, place)] => match told.iter().find(|h| h.at == m.from) {
                Some(h) => format!("click at [{x:.2}, {y:.2}] on {}", came(h)),
                None => format!("click at [{x:.2}, {y:.2}], {place}"),
            },
            many => format!("{} clicks", many.len()),
        },
        What::Layout(name) => format!("the user switched the layout to {name}"),
        What::Typing(_) => "typing".into(),
        What::Quiet(_) => "dead".into(),
        What::Idle(_) => "still".into(),
        What::Field => "pointer over a text field".into(),
        What::Said(text) => format!("says \"{text}\""),
        What::Stir(what) => format!("without a click this changes: {what}"),
    };
    format!("{when}: {what}")
}

fn quiet_camera(w: &mut Workspace, all: &[Happening]) -> String {
    let Some(first) = all.first() else {
        return String::new();
    };
    let window = w.window(first.at);
    let stays = camera(all, &window, w.take.dur_ms);
    let one = |s: &Stay| format!("{} on {}", say_span(s.from, s.to), place(&s.on));
    match stays.as_slice() {
        [] => "\nA quiet camera: wide all the time. Nothing here is too small to see.".into(),
        all => format!(
            "\nA quiet camera, wide wherever nothing is said: {}.",
            all.iter().map(one).collect::<Vec<_>>().join("; ")
        ),
    }
}

// A film that begins with nothing: all that it can be told is how to go on.
fn nothing(w: &Workspace) -> String {
    let scene = |c: &Clip| format!("{} {}", c.id, say_span(c.src_in_ms, c.src_out_ms));
    let all: Vec<String> = w.draft.clips.iter().map(scene).collect();
    format!(
        "This film shows no recording. All of it is made of scenes, and there are now: {}. The picture is wide unless the request says something else. Call how_to with films and then with scenes, list_assets for what the user has added, and write the film. Make the scenes as long as it needs.",
        all.join("; ")
    )
}

fn look(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    if w.draft.only_scenes() && w.take.clicks().is_empty() {
        return Ok(Reply::text(nothing(w)));
    }
    let (from, to) = (a.ms("from").unwrap_or(0), a.ms("to").unwrap_or(u32::MAX));
    let inside = |m: &Moment| m.to >= from && m.from <= to;
    let mut all = w.moments();
    all.retain(inside);
    let clicks = w.take.clicks();
    let mine = (0..clicks.len()).filter(|&i| (from..=to).contains(&clicks[i].t_ms));
    let mine: Vec<usize> = mine.collect();
    let told: Vec<Happening> = mine
        .iter()
        .take(MOST_CLICKS)
        .filter_map(|&i| w.happening(i))
        .collect();
    let write = |m: &[Moment]| {
        m.iter()
            .map(|m| line(m, &told))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut lines = write(&thin::fit(all, |m| tokens(&write(m)) <= ROOM));
    if lines.is_empty() {
        lines = "Nothing was clicked, typed or said.".to_string();
    }
    if mine.len() > MOST_CLICKS {
        lines += &format!(
            "\nWhat the clicks hit is told for the first {MOST_CLICKS}. Ask for a later part to hear of the others."
        );
    }
    lines += &quiet_camera(w, &told);
    Ok(Reply::text(format!("{}\n{lines}", head(w))))
}
