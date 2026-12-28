use super::{edit, span, Args, Facts, Ops};
use crate::edit::ops::api::EditOp;
use serde_json::{json, Value};

fn shape(a: &Args, id: &str) -> Value {
    let mut v = json!({
        "op": "update_text", "id": id, "text": a.text("text"), "style": a.text("style"),
        "pos": a.text("place"), "offset": a.get::<[f32; 2]>("shift"), "size": a.text("size"),
        "anim_in": a.text("enter"), "anim_out": a.text("leave"),
    });
    if let Some(sub) = a.text("sub") {
        v["sub"] = sub.into();
    }
    v
}

pub fn text_change(a: &Args, id: &str) -> Result<EditOp, String> {
    let mut v = shape(a, id);
    v["start_ms"] = json!(a.ms("from"));
    v["end_ms"] = json!(a.ms("to"));
    v["kind"] = json!(a.text("kind"));
    v["layer"] = json!(a.get::<u32>("layer"));
    edit(v)
}

pub fn caption(a: &Args) -> Ops {
    let (start_ms, end_ms) = span(a)?;
    Ok(vec![EditOp::AddCaption {
        start_ms,
        end_ms,
        text: a.text("text").unwrap_or_default(),
    }])
}

pub fn captions(f: &Facts) -> Ops {
    match f.doc.sounds.iter().any(|s| s.is_speech()) {
        true => Ok(vec![EditOp::CaptionSpeech]),
        false => Err("nothing was said with speak yet".into()),
    }
}

pub fn caption_change(a: &Args, id: &str) -> Result<EditOp, String> {
    edit(json!({
        "op": "update_caption", "id": id, "start_ms": a.ms("from"), "end_ms": a.ms("to"),
        "text": a.text("text"),
    }))
}
