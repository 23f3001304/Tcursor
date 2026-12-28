use super::{edit, Facts, Ops};
use crate::ai::director::draft::blocks::Block;
use crate::ai::director::draft::time::say_span;
use crate::ai::director::ops::read::Args;
use crate::edit::ops::api::EditOp;
use serde_json::json;

fn ms(a: &Args) -> Option<u32> {
    a.num("secs").map(|s| (s * 1000.0).round() as u32)
}

pub fn scene(a: &Args) -> Ops {
    Ok(vec![EditOp::AddScene {
        at_ms: a.ms("at"),
        ms: ms(a).ok_or("it needs \"secs\"")?,
    }])
}

pub fn change(a: &Args, b: &Block) -> Result<EditOp, String> {
    let ms = ms(a).filter(|_| !a.has("at"));
    let ms = ms.ok_or("only \"secs\" of a scene can be changed. move_clip puts it elsewhere")?;
    edit(json!({"op": "update_clip", "id": b.id, "src_out_ms": b.from + ms}))
}

impl Facts<'_> {
    // The things that are about the recorded screen have nothing to work on in a scene.
    pub(super) fn recorded(&self, (from, to): (u32, u32), what: &str) -> Result<(), String> {
        let scenes = self.doc.clips.iter().filter(|c| self.doc.is_scene(c));
        let mut over = scenes.filter(|c| from < c.src_out_ms && to > c.src_in_ms);
        over.next().map_or(Ok(()), |c| {
            Err(format!(
                "{} is the scene {}, which shows nothing of the recording, so {what}",
                say_span(from, to),
                c.id
            ))
        })
    }
}
