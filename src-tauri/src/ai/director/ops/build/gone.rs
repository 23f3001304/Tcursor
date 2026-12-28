use super::{edit, Facts, Ops};
use crate::ai::director::draft::blocks::{blocks, Block, BlockKind};
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use serde_json::json;

// An object is no block of the timeline, but it can be taken away like one.
pub fn one(id: &str, f: &Facts) -> Result<EditOp, String> {
    if f.doc.objects.iter().any(|o| o.id == id) {
        return Ok(EditOp::RemoveObject { id: id.into() });
    }
    remove(&f.block(id)?)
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

pub fn all(what: &str, doc: &EditDoc) -> Ops {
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
