use super::{Reply, Tool};
use crate::ai::director::draft::blocks::{area, blocks};
use crate::ai::director::draft::time::{say, say_span};
use crate::ai::director::draft::workspace::{Workspace, MOST_PICTURES};
use crate::ai::director::eyes::lit::lit;
use crate::ai::director::ops::kinds::{may, must, Kind};
use crate::ai::director::ops::read::Args;
use crate::ai::screen::Sort;
use crate::edit::object::{Kind as Way, Object, Of};
use crate::edit::ops::api::EditOp;
use crate::edit::ops::objects::ObjectChange;
use crate::objects::find::Glimpse;

const MOST: usize = 8;

pub const FIND_OBJECT: Tool = Tool {
    name: "find_object",
    title: "Finding an object",
    say: "Marks one thing of the recording, so that effects can be for it alone, or for everything but it: a button, a card, a chart, the person in front of the webcam. Give it a box from look_at_screen, or words that stand on it, or points on it. The answer has its id and a picture in which it is lit and all else is dark: look whether that is right, and if not call this again with the id. It is followed when the page scrolls or the person moves. Read how_to objects first.",
    timed: true,
    fields: &[
        must("name", Kind::Words(40), "A plain name for the user, in their language: Buy button."),
        must("at", Kind::At, "A moment at which it is there and can be seen well."),
        may("of", Kind::Pick(&["screen", "camera"]), "screen when left out. camera without anything else finds the person."),
        may("box", Kind::Area, "[x, y, width, height] from look_at_screen, for all that has straight sides: exact, and always possible."),
        may("words", Kind::Words(80), "Words that stand on it, when you have no box: it takes the surface they are on."),
        may("points", Kind::Spots(MOST), "Places on it, [x, y], for things with a shape of their own: a shoe in a photo, a logo, a hand. One is enough and finds all of it. On a page one finds the card or button there; for something that lies on a card give two."),
        may("not", Kind::Spots(MOST), "Places that must not belong to it, when too much was found."),
        may("outline", Kind::Flag, "With box: true finds the outline of what is in the box instead of the box."),
        may("round", Kind::Num(0.0, 540.0), "Only for a box: how round its corners are, in pixels of a picture 1080 high. Read off the picture when left out."),
        may("from", Kind::At, "When it can be seen. Left out, it is there for as long as what you use it for."),
        may("to", Kind::At, ""),
        may("id", Kind::Id, "Another try for an object that is there already. Effects for it stay."),
    ],
    run: find,
};

pub const LIST_OBJECTS: Tool = Tool {
    name: "list_objects",
    title: "Looking at the objects",
    say: "The objects of this video, found by you or by the user, with their ids and what is for them. With an id you see that one.",
    timed: true,
    fields: &[may("id", Kind::Id, "The one to look at.")],
    run: list,
};

// The surface that some words stand on, or the words themselves.
fn by_words(w: &mut Workspace, ms: u32, words: &str) -> Result<[f32; 4], String> {
    let wanted = words.trim().to_lowercase();
    let seen = w.screen(ms);
    let has = |name: &str| name.to_lowercase().contains(&wanted);
    let all = seen.things.iter().filter(|t| has(&t.name));
    let best = all.min_by(|a, b| {
        let of = |t: &crate::ai::screen::Thing| (t.sort == Sort::Words, t.at.size());
        let (a, b) = (of(a), of(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let at = best.map(|t| t.at).ok_or_else(|| {
        format!(
            "Nothing on the screen says \"{words}\" at {} s. Take a box from look_at_screen, or look with see and give points",
            say(ms)
        )
    })?;
    Ok([at.x.max(0.0), at.y.max(0.0), at.w, at.h])
}

fn told(w: &mut Workspace, a: &Args) -> Result<Object, String> {
    let at_ms = a.ms("at").unwrap_or(0);
    if at_ms > w.take.dur_ms {
        return Err(format!(
            "{} s lies in a scene, which has no recording. An object is found in the recording",
            say(at_ms)
        ));
    }
    let of = match a.text("of").as_deref() {
        Some("camera") if !w.has_webcam => return Err("This recording has no webcam".into()),
        Some("camera") => Of::Cam,
        _ => Of::Screen,
    };
    let spots = |key: &str| a.get::<Vec<[f32; 2]>>(key).unwrap_or_default();
    let on = spots("points").into_iter().map(|[x, y]| [x, y, 1.0]);
    let off = spots("not").into_iter().map(|[x, y]| [x, y, 0.0]);
    let mut o = Object {
        name: a.text("name").unwrap_or_default(),
        of,
        at_ms,
        rect: a.get("box"),
        points: on.chain(off).collect(),
        round: a.num("round").unwrap_or(0.0),
        start_ms: a.ms("from").unwrap_or(at_ms),
        end_ms: a.ms("to").unwrap_or(at_ms),
        ..Object::default()
    };
    if o.rect.is_none() && !a.has("points") && of == Of::Screen {
        let words = a.text("words").ok_or(
            "Say what it is: a \"box\" from look_at_screen, \"words\" that stand on it, or \"points\" on it",
        )?;
        o.rect = Some(by_words(w, at_ms, &words)?);
    }
    let shaped = a.get("outline") == Some(true) || !o.points.is_empty() || of == Of::Cam;
    o.kind = match (shaped, o.rect.is_some() || a.has("points")) {
        (false, _) => Way::Box,
        (true, true) => Way::Thing,
        (true, false) => Way::Person,
    };
    Ok(o)
}

fn way(o: &Object) -> String {
    let of = match o.of {
        Of::Screen => "on the screen",
        Of::Cam => "of the webcam",
    };
    let rect = o.rect.as_ref().map(area).unwrap_or_default();
    match o.kind {
        Way::Box if o.round > 0.0 => {
            format!("a box {of}, {rect}, corners {} round", o.round.round())
        }
        Way::Box => format!("a box {of}, {rect}"),
        Way::Thing => format!("an outline {of}"),
        Way::Person => format!("the person {of}"),
    }
}

fn shown(w: &mut Workspace, g: &Glimpse, reply: &mut Reply) -> Result<(), String> {
    if w.pictures >= MOST_PICTURES {
        reply.text += " There is no picture: you have looked as often as one video allows.";
        return Ok(());
    }
    let (jpeg, part) = lit(g)?;
    w.pictures += 1;
    if part[2] < 1.0 {
        reply.text += &format!(" The picture shows the part {} of it, larger.", area(&part));
    }
    reply.pictures.push(jpeg);
    Ok(())
}

fn find(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let id = a.text("id");
    if let Some(id) = &id {
        crate::ai::director::ops::build::only::known(&w.draft, id)?;
    }
    let wanted = told(w, a)?;
    let g = w.eyes.object(&wanted, !a.has("round"))?;
    if !g.seen() {
        return Err(format!(
            "Nothing was found there at {} s. Take another moment, or other points",
            say(wanted.at_ms)
        ));
    }
    let o = g.object.clone();
    let with = ObjectChange {
        name: Some(o.name.clone()),
        of: Some(o.of),
        kind: Some(o.kind),
        at_ms: Some(o.at_ms),
        rect: Some(o.rect),
        points: Some(o.points.clone()),
        round: Some(o.round),
        start_ms: Some(o.start_ms),
        end_ms: Some(o.end_ms),
    };
    let op = match id.clone() {
        Some(id) => EditOp::UpdateObject { id, with },
        None => EditOp::AddObject { with },
    };
    let acts = w.edit(vec![op]).ok_or("It is like that already")?;
    let made = acts.iter().flat_map(|a| a.made.first().cloned()).next();
    let id = id.or(made).unwrap_or_default();
    w.push_step(&format!("Marks \"{}\"", o.name), acts);
    let all = w.draft.objects.clone();
    w.eyes.follow(&all);
    let mut reply = Reply::text(format!("{id} is \"{}\": {}.", o.name, way(&o)));
    if wanted.kind == Way::Thing && o.kind == Way::Box {
        reply.text += match wanted.points.len() {
            1 => " That is all of the surface under your point. For one thing that lies on it, give two points on that thing.",
            _ => " The models that find outlines are not on this computer, so this is the surface under your point.",
        };
    }
    shown(w, &g, &mut reply)?;
    reply.text += &format!(" Is that right? Then use it as \"only\": {{\"object\": \"{id}\"}}.");
    Ok(reply)
}

fn line(w: &Workspace, o: &Object) -> String {
    let word = format!("\"{}\"", o.id);
    let doc = serde_json::to_value(&w.draft).unwrap_or_default();
    let of = |key: &str| doc[key].as_array().cloned().unwrap_or_default();
    let all = of("looks").into_iter().chain(of("effects"));
    // Every mention of an object in a block is its id as a word of its own.
    let mine = all.filter(|v| v.to_string().contains(&word));
    let mine: Vec<String> = mine
        .filter_map(|v| v["id"].as_str().map(String::from))
        .collect();
    let known = blocks(&w.draft);
    let used: Vec<&str> = known
        .iter()
        .map(|b| b.id.as_str())
        .filter(|id| mine.iter().any(|m| m == id))
        .collect();
    let used = match used.is_empty() {
        true => "nothing is for it yet".to_string(),
        false => format!("used by {}", used.join(", ")),
    };
    let when = match o.start_ms < o.end_ms {
        true => say_span(o.start_ms, o.end_ms),
        false => format!("at {} s", say(o.start_ms)),
    };
    format!("{} \"{}\": {}, {when}, {used}", o.id, o.name, way(o))
}

fn list(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let all = w.draft.objects.clone();
    let Some(id) = a.text("id") else {
        if all.is_empty() {
            return Ok(Reply::text(
                "There are no objects yet. find_object makes them.",
            ));
        }
        let lines: Vec<String> = all.iter().map(|o| line(w, o)).collect();
        return Ok(Reply::text(lines.join("\n")));
    };
    crate::ai::director::ops::build::only::known(&w.draft, &id)?;
    let o = all.into_iter().find(|o| o.id == id).ok_or("it is gone")?;
    let g = w.eyes.object(&o, false)?;
    let mut reply = Reply::text(format!("{}. As it is at {} s.", line(w, &o), say(o.at_ms)));
    shown(w, &g, &mut reply)?;
    Ok(reply)
}

#[cfg(test)]
#[path = "objects_tests.rs"]
mod tests;
