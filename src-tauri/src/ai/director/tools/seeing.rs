use super::{Reply, Tool};
use crate::ai::director::draft::time::{say, say_span};
use crate::ai::director::draft::workspace::{Workspace, MOST_PICTURES};
use crate::ai::director::eyes::sheet::{crop, sheet, Cell};
use crate::ai::director::ops::kinds::{may, must, Field, Kind};
use crate::ai::director::ops::read::Args;

const OF: Field = may(
    "of",
    Kind::Pick(&["draft", "recording"]),
    "draft: the finished picture with every edit, the usual choice. recording: the bare screen, for finding things and for boxes.",
);
const PART: Field = may(
    "box",
    Kind::Area,
    "[x, y, width, height], to see only that part of the picture, larger.",
);
const LONGEST_MS: u32 = 8_000;

pub const SEE: Tool = Tool {
    name: "see",
    title: "Watching the recording",
    say: "Look at up to nine moments, as one picture with a number and a time above each. Fewer moments are larger: use one or two to read small things, nine for an overview. Boxes for effects are parts of the recording's picture, so measure them there.",
    timed: true,
    fields: &[must("moments", Kind::Moments(9), ""), OF, PART],
    run: see,
};

pub const SEE_MOTION: Tool = Tool {
    name: "see_motion",
    title: "Checking how it moves",
    say: "Look at a short stretch as frames at even steps, to judge movement: where a zoom goes, how an effect enters, what a cut looks like. At most 8 seconds.",
    timed: true,
    fields: &[
        must("from", Kind::At, ""),
        must("to", Kind::At, ""),
        may("frames", Kind::Num(3.0, 9.0), "6 when left out."),
        OF,
        PART,
    ],
    run: motion,
};

// Which moment to show and where it lies: on the recording's clock, or on the finished video's.
enum At {
    Recorded(u32),
    Finished(u32, u32),
}

fn look(w: &mut Workspace, at: Vec<At>, a: &Args, strip: bool) -> Result<Reply, String> {
    if w.pictures >= MOST_PICTURES {
        return Err(format!(
            "You have looked {MOST_PICTURES} times, which is the most for one video. Go on with what you know"
        ));
    }
    let part: Option<[f32; 4]> = a.get("box");
    let finished = at.iter().any(|at| matches!(at, At::Finished(..)));
    let mut cells = Vec::new();
    for (i, at) in at.into_iter().enumerate() {
        let (ms, frame) = match at {
            At::Recorded(ms) => (ms, w.eyes.recording(ms)?),
            At::Finished(out, ms) => (ms, w.eyes.draft(&w.draft, out)?),
        };
        cells.push(Cell {
            label: format!("{}   {} s", i + 1, say(ms)),
            frame: part.map_or_else(|| frame.clone(), |p| crop(&frame, p)),
        });
    }
    let said: Vec<String> = cells.iter().map(|c| c.label.replace("   ", ": ")).collect();
    let picture = sheet(cells, strip)?;
    w.pictures += 1;
    let missed = if finished {
        w.eyes.missed()
    } else {
        Vec::new()
    };
    let missed: String = missed.iter().map(|m| format!(" {m}")).collect();
    Ok(Reply {
        text: format!("In reading order: {}.{missed}", said.join(", ")),
        pictures: vec![picture],
        error: false,
    })
}

fn bare(a: &Args) -> bool {
    a.text("of").as_deref() == Some("recording")
}

// A scene has no picture of its own in the recording.
fn recorded(w: &Workspace, last: Option<u32>) -> Result<(), String> {
    let over = last.filter(|t| *t > w.take.dur_ms);
    over.map_or(Ok(()), |t| {
        Err(format!(
            "{} lies in a scene, which has no recording. Leave \"of\" out to see the finished picture",
            say(t)
        ))
    })
}

fn see(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let moments = a.moments("moments").unwrap_or_default();
    if bare(a) {
        recorded(w, moments.iter().copied().max())?;
        return look(w, moments.into_iter().map(At::Recorded).collect(), a, false);
    }
    let clock = w.clock();
    let (mut at, mut gone) = (Vec::new(), Vec::new());
    for ms in moments {
        match clock.nearest(ms) {
            Some(out) => at.push(At::Finished(out, ms)),
            None => gone.push(say(ms)),
        }
    }
    let gone = match gone.len() {
        0 => String::new(),
        _ => format!(
            " Not in the finished video, so not shown: {} s.",
            gone.join(", ")
        ),
    };
    if at.is_empty() {
        return Err(format!("There is nothing to show.{gone}"));
    }
    let mut reply = look(w, at, a, false)?;
    reply.text += &gone;
    Ok(reply)
}

fn motion(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let (from, to) = (a.ms("from").unwrap_or(0), a.ms("to").unwrap_or(0));
    if to - from > LONGEST_MS {
        return Err(format!(
            "{} is too long to judge movement. Ask for {} s at most",
            say_span(from, to),
            say(LONGEST_MS)
        ));
    }
    let n = a.num("frames").unwrap_or(6.0).round() as u32;
    let steps = |lo: u32, hi: u32| (0..n).map(move |i| lo + (hi - lo) * i / (n - 1));
    if bare(a) {
        recorded(w, Some(to))?;
        return look(w, steps(from, to).map(At::Recorded).collect(), a, true);
    }
    let clock = w.clock();
    let ends = clock.nearest(from).zip(clock.nearest(to));
    let (lo, hi) = ends.filter(|(lo, hi)| hi > lo).ok_or_else(|| {
        format!(
            "{} does not start and end in the finished video, in this order. Pick moments that are kept",
            say_span(from, to)
        )
    })?;
    let at = steps(lo, hi).map(|out| At::Finished(out, clock.recorded_at(out)));
    look(w, at.collect(), a, true)
}
