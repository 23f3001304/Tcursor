use super::{Reply, Tool};
use crate::ai::director::board::{notes, page, sheet_of, story, Board, Frame, MOST_FRAMES};
use crate::ai::director::draft::blocks::name_of;
use crate::ai::director::draft::time::{say, to_ms};
use crate::ai::director::draft::workspace::{Workspace, MOST_PICTURES};
use crate::ai::director::eyes::sheet::{jpeg, sheet, under, Cell};
use crate::ai::director::ops::kinds::{may, Kind};
use crate::ai::director::ops::read::Args;
use base64::{engine::general_purpose::STANDARD, Engine};

// Pairs of a sketch and its film picture that go into one picture.
const PAIRS: usize = 6;
const PAIR_WIDE: u32 = 640;

pub const STORYBOARD: Tool = Tool {
    name: "storyboard",
    title: "Sketching the main frames",
    say: "Draw the film as a pencil sketch BEFORE you make any of it, and show it to yourself and the user: every main frame, and between two of them what of the first turns into what of the second. Answers with the drawing and with what is weak about it. Send frames again to change them, until nothing is weak that you did not choose. Later, with `beside`, it lays each sketched frame over the same moment of your film.",
    timed: false,
    fields: &[
        may(
            "story",
            Kind::Part(&story::FIELDS),
            "What happens in the film, in five lines: how_to story. Needed the first time, all five.",
        ),
        may(
            "rule",
            Kind::Words(200),
            "The one actor and the one law of this film, in a sentence. Needed the first time.",
        ),
        may(
            "frames",
            Kind::Frames(MOST_FRAMES),
            "The main frames, or only those that change: a frame with an id that is there already takes its place.",
        ),
        may("out", Kind::Ids, "Frames to throw away."),
        may(
            "beside",
            Kind::Flag,
            "true: the sketch over the film, frame by frame, instead of the sketch alone.",
        ),
    ],
    run: storyboard,
};

fn change(w: &mut Workspace, a: &Args) -> Result<(), String> {
    let new: Vec<Frame> = a.get("frames").unwrap_or_default();
    let out: Vec<String> = a.get("out").unwrap_or_default();
    let screen = &w.take.log.screen;
    let mut next = Board {
        sheet: sheet_of(&name_of(&w.draft.aspect), (screen.w, screen.h)),
        ..w.board.clone()
    };
    if let Some(told) = a.get("story") {
        next.story = told;
    }
    let blank = next.story.missing();
    if !blank.is_empty() {
        return Err(format!("The first sketch needs \"story\", and in it {}. A film without them is a list: read how_to story", blank.join(", ")));
    }
    if let Some(rule) = a.text("rule") {
        next.rule = rule;
    }
    if next.rule.is_empty() {
        return Err("The first sketch needs \"rule\": who is the actor of this film, and what is the law it keeps?".into());
    }
    next.put(new, &out)?;
    w.board = next;
    Ok(())
}

fn beside(w: &mut Workspace) -> Result<Reply, String> {
    let ends = w.clock().finished_ms();
    let n = w.board.frames.len();
    let (mut cells, mut late) = (Vec::new(), Vec::new());
    for i in 0..n {
        let f = &w.board.frames[i];
        let (name, at) = (f.id.clone(), to_ms(f.at as f64).unwrap_or_default());
        if at >= ends {
            late.push(name);
            continue;
        }
        let film = w.eyes.draft(&w.draft, at)?;
        cells.push(Cell {
            label: format!("{}   {} s", name, say(at)),
            frame: under(page::alone(&w.board, i, PAIR_WIDE), film)?,
        });
    }
    let mut text = "Each time the sketch and the film at that moment. Where the film is weaker than its sketch, the film is wrong: too small, too flat, too empty, something forgotten.".to_string();
    if !late.is_empty() {
        text += &format!(" After the end of the film: {}.", late.join(", "));
    }
    let mut pictures = Vec::new();
    while !cells.is_empty() {
        let rest = cells.split_off(cells.len().min(PAIRS));
        pictures.push(sheet(std::mem::replace(&mut cells, rest), false)?);
    }
    Ok(Reply {
        text,
        pictures,
        error: false,
    })
}

fn drawn(w: &mut Workspace) -> Result<Reply, String> {
    let pages = page::pages(&w.board);
    let pictures: Vec<Vec<u8>> = pages.iter().map(jpeg).collect::<Result<_, _>>()?;
    let url = |jpg: &Vec<u8>| format!("data:image/jpeg;base64,{}", STANDARD.encode(jpg));
    w.sketch = pictures.iter().map(url).collect();
    if let Some(show) = &w.drawn {
        show(&w.sketch);
    }
    let weak = notes::notes(&w.board);
    let mut text = match weak.len() {
        0 => "Nothing about it is weak on paper. Look at it once more yourself: is there a frame that somebody would remember?".to_string(),
        n => format!("{n} weak places:\n- {}", weak.join("\n- ")),
    };
    if w.board.frames.len() > 1 {
        text += "\nFrames that become graphics of their own: what goes over comes in with \"carry\" from its part in the graphic before (\"drawing\").";
    }
    Ok(Reply {
        text,
        pictures,
        error: false,
    })
}

fn storyboard(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    if w.pictures >= MOST_PICTURES {
        return Err(format!(
            "You have looked {MOST_PICTURES} times, which is the most for one video. Go on with what you know"
        ));
    }
    if ["story", "rule", "frames", "out"].iter().any(|k| a.has(k)) {
        change(w, a)?;
    }
    if w.board.frames.is_empty() {
        return Err("There is no sketch yet. Send \"story\", \"rule\" and \"frames\"".into());
    }
    w.pictures += 1;
    match a.get("beside") {
        Some(true) => beside(w),
        _ => drawn(w),
    }
}

#[cfg(test)]
#[path = "sketch_tests.rs"]
mod tests;
