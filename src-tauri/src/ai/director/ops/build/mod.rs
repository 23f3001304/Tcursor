use super::kinds::OpSpec;
use super::near::or_near;
use super::old::OLD_TEXT;
use super::read::{fields, read, Args};
use super::table::{spec, CHANGE};
use crate::ai::director::draft::blocks::{blocks, name_of, Block, BlockKind};
use crate::ai::director::draft::time::say_span;
use crate::ai::plan::schema::NEW_ID;
use crate::ai::screen::shots::framing::Shot;
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use serde_json::{json, Value};

mod drawn;
mod looks;
pub mod motion;
mod own;
mod scenes;
pub mod sound;
pub mod style;
mod words;

pub use looks::takes;

type Ops = Result<Vec<EditOp>, String>;

// What an op is checked against besides its own fields.
pub struct Facts<'a> {
    pub doc: &'a EditDoc,
    pub dur_ms: u32,
    pub has_webcam: bool,
    // The framing of the part a zoom is on, worked out from what the screen shows there.
    pub shot: Option<Shot>,
}

fn edit(v: Value) -> Result<EditOp, String> {
    serde_json::from_value(v).map_err(|e| format!("this could not be read: {e}"))
}

fn span(a: &Args) -> Result<(u32, u32), String> {
    a.ms("from")
        .zip(a.ms("to"))
        .ok_or_else(|| "it needs \"from\" and \"to\"".to_string())
}

impl Facts<'_> {
    fn block(&self, id: &str) -> Result<Block, String> {
        let all = blocks(self.doc);
        if let Some(b) = all.iter().find(|b| b.id == id) {
            return Ok(b.clone());
        }
        let ids: Vec<&str> = all.iter().map(|b| b.id.as_str()).take(40).collect();
        Err(if ids.is_empty() {
            format!("There is no block \"{id}\": the draft is empty")
        } else {
            format!(
                "There is no block \"{id}\". The blocks are {}",
                ids.join(", ")
            )
        })
    }

    fn clip(&self, a: &Args) -> Result<Block, String> {
        let b = self.block(&a.text("id").unwrap_or_default())?;
        if b.kind == BlockKind::Clip {
            return Ok(b);
        }
        Err(format!("{} is a {}, not a clip", b.id, b.op()))
    }

    fn webcam(&self) -> Result<(), String> {
        if self.has_webcam {
            return Ok(());
        }
        Err("This recording has no webcam".into())
    }
}

// Turns one op of the model into the edits it stands for. Everything the edit itself would quietly
// bend or drop is refused here instead, with the reason.
pub fn build(v: &Value, f: &Facts) -> Ops {
    let (spec, a) = read(v, f.dur_ms)?;
    match spec.name {
        "zoom" => motion::zoom(&a, f),
        "cut" => {
            let (start_ms, end_ms) = span(&a)?;
            Ok(vec![EditOp::AddCut { start_ms, end_ms }])
        }
        "speed" => {
            let (start_ms, end_ms) = span(&a)?;
            let factor = a.num("times").unwrap_or(1.0);
            Ok(vec![EditOp::SetSpeed {
                start_ms,
                end_ms,
                factor,
            }])
        }
        "trim" => {
            let (in_ms, out_ms) = span(&a)?;
            f.recorded(
                (in_ms, out_ms),
                "trim leaves it alone. Name the part of the recording",
            )?;
            Ok(vec![EditOp::SetTrim { in_ms, out_ms }])
        }
        "split" => Ok(vec![EditOp::SplitAt {
            at_ms: a.ms("at").unwrap_or(0),
        }]),
        "move_clip" => Ok(vec![EditOp::MoveClip {
            id: f.clip(&a)?.id,
            to_index: a.num("place").unwrap_or(0.0) as usize,
        }]),
        "join" => join(&a, f),
        "dissolve" => dissolve(&a, f),
        "scene" => scenes::scene(&a),
        "layout" => f.webcam().and_then(|_| motion::layout(&a, f)),
        "camera" => f.webcam().and_then(|_| motion::camera(&a)),
        "text" => own::text(&a),
        "effect" => own::effect(&a),
        "graphic" => drawn::graphic(&a),
        "sound" => sound::sound(&a, f),
        "caption" => words::caption(&a),
        "captions" => words::captions(f),
        "look" => looks::look(&a),
        "mix" => looks::mix(&a),
        "mark" => looks::mark(&a),
        "style" => style::style(&a, f),
        "aspect" => Ok(vec![edit(
            json!({"op": "set_aspect", "aspect": a.text("shape")}),
        )?]),
        CHANGE => change(v, &f.block(&a.text("id").unwrap_or_default())?, f),
        "remove" => {
            let ids: Vec<String> = a.get("ids").unwrap_or_default();
            ids.iter().map(|id| remove(&f.block(id)?)).collect()
        }
        "clear" => clear(&a.text("what").unwrap_or_default(), f.doc),
        other => Err(format!("There is no op \"{other}\"")),
    }
}

fn join(a: &Args, f: &Facts) -> Ops {
    let c = f.clip(a)?;
    let clips = &f.doc.clips;
    let i = clips.iter().position(|k| k.id == c.id).unwrap_or(0);
    let (this, next) = (&clips[i], clips.get(i + 1));
    let next = next.ok_or_else(|| format!("{} is the last clip", c.id))?;
    let same = f.doc.is_scene(this) == f.doc.is_scene(next);
    if this.src_out_ms != next.src_in_ms || !same {
        return Err(format!(
            "{} does not go on where {} ends, so they were never one",
            next.id, c.id
        ));
    }
    let longer = json!({"op": "update_clip", "id": c.id, "src_out_ms": next.src_out_ms});
    let gone = EditOp::RemoveClip {
        id: next.id.clone(),
    };
    Ok(vec![gone, edit(longer)?])
}

fn dissolve(a: &Args, f: &Facts) -> Ops {
    let c = f.clip(a)?;
    if f.doc.clips.first().is_some_and(|first| first.id == c.id) {
        return Err(format!(
            "{} is the first clip, so there is nothing to dissolve from",
            c.id
        ));
    }
    let ms = (a.num("secs").unwrap_or(0.0) * 1000.0).round() as u32;
    Ok(vec![edit(
        json!({"op": "update_clip", "id": c.id, "transition_in_ms": ms}),
    )?])
}

fn maker(b: &Block) -> Result<&'static OpSpec, String> {
    match b.kind {
        BlockKind::Clip if b.by.is_none() => {
            Err("a clip is changed with move_clip and dissolve, or shortened with cut".into())
        }
        BlockKind::Text => Ok(&OLD_TEXT),
        _ => spec(b.op()).ok_or_else(|| "this block cannot be changed".to_string()),
    }
}

// INVARIANT: a changed end is measured against the block's other end. The edit would otherwise
// pull that one along and leave a block without length.
fn change(v: &Value, b: &Block, f: &Facts) -> Ops {
    let spec = maker(b)?;
    let a = fields(v, spec.name, spec.fields, true, f.dur_ms)?;
    let (from, to) = (a.ms("from").unwrap_or(b.from), a.ms("to").unwrap_or(b.to));
    if (a.has("from") || a.has("to")) && to <= from {
        return Err(format!(
            "{} would run from {}, which is no time at all. Give both \"from\" and \"to\"",
            b.id,
            say_span(from, to)
        ));
    }
    let id = b.id.as_str();
    let (start_ms, end_ms) = (a.ms("from"), a.ms("to"));
    let op = match b.kind {
        BlockKind::Zoom => motion::zoom_change(&a, id, f),
        BlockKind::Layout => motion::layout_change(&a, id),
        BlockKind::Camera => motion::camera_change(&a, id),
        BlockKind::Text => words::text_change(&a, id),
        BlockKind::Caption => words::caption_change(&a, id),
        BlockKind::Look if b.by == Some("graphic") => drawn::change(&a, id, f.doc),
        BlockKind::Look if b.by.is_some() => own::change(&a, id, f.doc),
        BlockKind::Look => looks::look_change(&a, id, f.doc),
        BlockKind::Mark => looks::mark_change(&a, id, f.doc),
        BlockKind::Cut => edit(json!({
            "op": "update_cut", "id": id, "start_ms": start_ms, "end_ms": end_ms,
        })),
        BlockKind::Speed => edit(json!({
            "op": "update_speed", "id": id, "start_ms": start_ms, "end_ms": end_ms,
            "factor": a.num("times"),
        })),
        BlockKind::Sound | BlockKind::Music | BlockKind::Voice => sound::change(&a, id, f),
        BlockKind::Clip => scenes::change(&a, b),
    };
    Ok(vec![op?])
}

fn remove(b: &Block) -> Result<EditOp, String> {
    let op = match b.kind {
        BlockKind::Zoom => "remove_zoom",
        BlockKind::Cut => "remove_cut",
        BlockKind::Speed => "remove_speed",
        BlockKind::Clip => "remove_clip",
        BlockKind::Layout => "remove_layout_seg",
        BlockKind::Text => "remove_text",
        BlockKind::Caption => "remove_caption",
        BlockKind::Look => "remove_look",
        BlockKind::Mark => "remove_effect",
        BlockKind::Camera => "remove_camera_move",
        BlockKind::Sound | BlockKind::Music | BlockKind::Voice => "remove_sound",
    };
    edit(json!({"op": op, "id": b.id}))
}

fn clear(what: &str, doc: &EditDoc) -> Ops {
    let all = blocks(doc);
    let ops: Result<Vec<EditOp>, String> = all
        .iter()
        .filter(|b| b.many() == what)
        .map(remove)
        .collect();
    match ops {
        Ok(v) if v.is_empty() => Err(format!("there are no {what} in the draft")),
        other => other,
    }
}

// A key that must be one of a list, with the nearest ones when it is not.
fn known<'a, T>(
    key: &str,
    what: &str,
    found: Option<T>,
    all: impl Iterator<Item = &'a str>,
) -> Result<T, String> {
    found.ok_or_else(|| {
        format!(
            "There is no {what} \"{key}\".{} See list_looks",
            or_near(key, all)
        )
    })
}

fn wire(v: Option<impl serde::Serialize>) -> Option<String> {
    v.map(|v| name_of(&v))
}

fn newest(op: Result<EditOp, String>, first: EditOp) -> Ops {
    Ok(vec![first, op?])
}

const NEW: &str = NEW_ID;

#[cfg(test)]
#[path = "../build_tests.rs"]
pub mod tests;
