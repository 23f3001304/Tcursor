use super::screen::say_shot;
use super::{Reply, Tool};
use crate::ai::director::check::{check, voice};
use crate::ai::director::draft::blocks::{blocks, line, name_of, Block, BlockKind};
use crate::ai::director::draft::plan::Act;
use crate::ai::director::draft::time::{say, say_span, to_ms};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::build::{build, style, Facts};
use crate::ai::director::ops::kinds::{may, must, Kind};
use crate::ai::director::ops::read::Args;
use crate::ai::screen::shots::framing::{Shot, CLOSEST, TIGHT};
use crate::ai::screen::Area;
use serde_json::Value;

const SHORTEST_VIDEO_MS: u32 = 1_000;
const WHY_MAX: usize = 120;

pub const READ_EDIT: Tool = Tool {
    name: "read_edit",
    title: "Reading the edit",
    say: "The draft as it is now: its shape, its length, what is kept, and every block with its id, its times and what matters about it. The draft starts as the user's own edit.",
    timed: true,
    fields: &[
        may(
            "captions",
        Kind::Flag,
        "true lists every caption too. Otherwise only their number is given.",
        ),
        may(
            "id",
            Kind::Id,
            "One graphic, with everything it is made of.",
        ),
    ],
    run: read_edit,
};

pub const APPLY: Tool = Tool {
    name: "apply",
    title: "Editing",
    say: "Change the draft. Put everything that serves one idea into one call: the user sees each call as one step, with your reason, and can switch it off. Every op is checked on its own; the answer says what was made, with ids, and what was refused and why. Send the refused ones again, corrected.",
    timed: true,
    fields: &[
        must(
            "why",
            Kind::Words(WHY_MAX),
            "A few plain words for the user, in their language, saying what this step does: Adding a title at the start.",
        ),
        must("ops", Kind::Ops(40), "They are applied in this order."),
    ],
    run: apply,
};

pub const CHECK: Tool = Tool {
    name: "check",
    title: "Checking the edit",
    say: "Looks for what usually goes wrong: effects that fight for one place, words that are gone before they can be read, effects over reading time, long stretches where nothing happens or the picture is empty, one layout again and again, too much at once, cuts in the middle of a word. Call it before you finish.",
    timed: true,
    fields: &[],
    run: check_draft,
};

pub const FINISH: Tool = Tool {
    name: "finish",
    title: "Finishing",
    say: "The draft is ready. The user is shown its steps and decides what to keep; nothing is saved before that.",
    timed: false,
    fields: &[must(
        "summary",
        Kind::Words(600),
        "Two or three plain sentences for the user, in their language: what the video is now, and anything you need to ask them.",
    )],
    run: finish,
};

fn lengths(w: &Workspace) -> String {
    let ends = match w.ends_ms() {
        end if end > w.take.dur_ms => format!(", the last scene ends at {}", say(end)),
        _ => String::new(),
    };
    format!(
        "The finished video is {} s long (the recording {} s{ends})",
        say(w.clock().finished_ms()),
        say(w.take.dur_ms)
    )
}

// All of one drawing, as the op `graphic` takes it.
fn drawing(w: &Workspace, id: &str) -> Result<Reply, String> {
    let look = w.draft.looks.iter().find(|k| k.id == id);
    let art = look.and_then(|k| k.art.as_deref());
    let art =
        art.ok_or_else(|| format!("{id} is no graphic. Without an id, all blocks are listed"))?;
    serde_json::to_string(art)
        .map(Reply::text)
        .map_err(|e| e.to_string())
}

fn read_edit(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    if let Some(id) = a.text("id") {
        return drawing(w, &id);
    }
    let kept: Vec<String> = w
        .clock()
        .kept()
        .iter()
        .map(|&(s, e)| match s >= w.take.dur_ms {
            true => format!("{} (scene)", say_span(s, e)),
            false => say_span(s, e),
        })
        .collect();
    let all = blocks(&w.draft);
    let (captions, mut rest): (Vec<Block>, Vec<Block>) =
        all.into_iter().partition(|b| b.kind == BlockKind::Caption);
    if a.get("captions") == Some(true) {
        rest.extend(captions);
    } else if !captions.is_empty() {
        rest.retain(|b| b.kind != BlockKind::Caption);
        return Ok(Reply::text(format!(
            "{}\n{} captions",
            told(w, &kept, &rest),
            captions.len()
        )));
    }
    Ok(Reply::text(told(w, &kept, &rest)))
}

fn told(w: &Workspace, kept: &[String], all: &[Block]) -> String {
    let lines: Vec<String> = all.iter().map(line).collect();
    let lines = if lines.is_empty() {
        "There are no blocks yet.".to_string()
    } else {
        lines.join("\n")
    };
    format!(
        "{}. Shape {}. Style: {}. Kept, in the order it plays: {}.\n{lines}",
        lengths(w),
        name_of(&w.draft.aspect),
        style::now(&w.draft, w.has_webcam),
        kept.join(", ")
    )
}

// How the part that a zoom is on fits into the picture. `None` for every op that has no such part.
fn framed(w: &mut Workspace, op: &Value) -> Option<Shot> {
    let on: [f32; 4] = serde_json::from_value(op["on"].clone()).ok()?;
    let id = op["id"].as_str().unwrap_or_default();
    let was = w.draft.zooms.iter().find(|z| z.id == id);
    let was = was.map(|z| (z.start_ms, z.end_ms));
    if op["do"] != "zoom" && was.is_none() {
        return None;
    }
    let of = |key: &str| op[key].as_f64().and_then(to_ms);
    let from = of("from").or(was.map(|s| s.0))?;
    let to = of("to").or(was.map(|s| s.1)).filter(|t| *t > from)?;
    let closest = if op["tight"] == true { TIGHT } else { CLOSEST };
    w.shot(&Area::of(on), from, to, closest)
}

fn one(w: &mut Workspace, op: &Value) -> Result<Vec<Act>, String> {
    let shot = framed(w, op);
    let ops = build(
        op,
        &Facts {
            doc: &w.draft,
            dur_ms: w.ends_ms(),
            has_webcam: w.has_webcam,
            shot,
        },
    )?;
    let was = w.draft.clone();
    let acts = w
        .edit(ops)
        .ok_or("nothing changed: the draft is already like that, or there is no room for it")?;
    let short = w.clock().finished_ms() < SHORTEST_VIDEO_MS;
    let short = short.then(|| "this would leave nothing of the video".into());
    if let Some(why) = short.or_else(|| voice::waits(&was, &w.draft, op)) {
        w.draft = was;
        return Err(why);
    }
    Ok(acts)
}

fn made(w: &mut Workspace, op: &Value, acts: &[Act]) -> String {
    let ids: Vec<&String> = acts.iter().flat_map(|a| &a.made).collect();
    let mut now: Vec<String> = blocks(&w.draft)
        .iter()
        .filter(|b| ids.contains(&&b.id))
        .map(line)
        .collect();
    let zooms = w.draft.zooms.iter();
    let touched = zooms.filter(|z| ids.contains(&&z.id) || op["id"] == z.id.as_str());
    for z in touched.cloned().collect::<Vec<_>>() {
        now.extend(w.shown(&z).map(|s| say_shot(&s)));
    }
    if now.is_empty() {
        "done".into()
    } else {
        now.join(", ")
    }
}

fn scenes(w: &Workspace) -> Vec<Block> {
    let mut all = blocks(&w.draft);
    all.retain(|b| b.op() == "scene");
    all
}

// A scene that gets longer or goes moves the ones behind it, with all that stands on them.
fn went(was: &[Block], now: &[Block]) -> String {
    let old = |b: &Block| was.iter().find(|o| o.id == b.id).cloned();
    let moved = now
        .iter()
        .filter(|b| old(b).is_some_and(|o| o.from != b.from));
    let said: Vec<String> = moved
        .map(|b| format!("{} is at {} now", b.id, say_span(b.from, b.to)))
        .collect();
    match said.is_empty() {
        true => String::new(),
        false => format!(
            ", and with all that stands on it, scene {}",
            said.join(", ")
        ),
    }
}

fn apply(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let ops: Vec<Value> = a.get("ops").unwrap_or_default();
    let (mut said, mut all, mut refused) = (Vec::new(), Vec::new(), 0);
    for (i, op) in ops.iter().enumerate() {
        let name = op["do"].as_str().unwrap_or("?");
        let (was, stood) = (w.clock().finished_ms(), scenes(w));
        match one(w, op) {
            Ok(acts) => {
                let mut line = format!("{} {name}: {}", i + 1, made(w, op, &acts));
                line += &went(&stood, &scenes(w));
                let gone = was.saturating_sub(w.clock().finished_ms());
                if name == "remove" && gone > 0 {
                    line += &format!(", and {} s of the video went with it", say(gone));
                }
                said.push(line);
                all.extend(acts);
            }
            Err(why) => {
                refused += 1;
                said.push(format!("{} {name}: REFUSED. {why}", i + 1));
            }
        }
    }
    let none = all.is_empty();
    if !none {
        let why = a.text("why").unwrap_or_default();
        w.push_step(why.trim(), all);
    }
    let head = match refused {
        0 => "All applied.".to_string(),
        n => format!("{} applied, {n} refused.", ops.len() - n),
    };
    Ok(Reply {
        text: format!("{head} {}.\n{}", lengths(w), said.join("\n")),
        pictures: Vec::new(),
        error: none,
    })
}

fn check_draft(w: &mut Workspace, _: &Args) -> Result<Reply, String> {
    let found = check(w);
    let found = if found.is_empty() {
        "Nothing stands out. Look at the draft itself to be sure.".to_string()
    } else {
        found.join("\n")
    };
    Ok(Reply::text(format!("{}.\n{found}", lengths(w))))
}

fn finish(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    w.done = a.text("summary").map(|s| s.trim().to_string());
    Ok(Reply::text("The user has the plan now. You are done."))
}
