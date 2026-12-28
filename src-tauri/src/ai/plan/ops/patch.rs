use crate::ai::context::items::ItemKind;
use crate::edit::model::ZoomTarget;
use crate::edit::ops::api::EditOp;
use crate::edit::text::{TextAnchor, TextSize};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patch {
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub scale: Option<f32>,
    pub target: Option<ZoomTarget>,
    pub glide_ms: Option<(u32, u32)>,
    pub layout: Option<String>,
    pub radius: Option<f32>,
    pub dim: Option<f32>,
    pub strength: Option<f32>,
    pub rect: Option<[f32; 4]>,
    pub factor: Option<f32>,
    pub text: Option<String>,
    pub sub: Option<Option<String>>,
    pub pos: Option<TextAnchor>,
    pub size: Option<TextSize>,
}

impl Patch {
    pub fn is_empty(&self) -> bool {
        *self == Patch::default()
    }

    pub fn op(self, kind: ItemKind, id: &str) -> Option<EditOp> {
        let id = id.to_string();
        let (start_ms, end_ms) = (self.start_ms, self.end_ms);
        Some(match kind {
            ItemKind::Zoom => EditOp::UpdateZoom {
                id,
                start_ms,
                end_ms,
                scale: self.scale,
                target: self.target,
                easing: None,
                zoom_in_ms: self.glide_ms.map(|g| g.0),
                zoom_out_ms: self.glide_ms.map(|g| g.1),
                layer: None,
                smart_typing: None,
                easing_out: None,
            },
            ItemKind::Layout => EditOp::UpdateLayoutSeg {
                id,
                start_ms,
                end_ms,
                layout: self.layout,
                transition_ms: None,
                easing: None,
                transition_out_ms: None,
                easing_out: None,
            },
            ItemKind::Spotlight | ItemKind::Mask | ItemKind::Highlight => EditOp::UpdateEffect {
                id,
                start_ms,
                end_ms,
                fade_in_ms: None,
                fade_out_ms: None,
                mode: None,
                dim: self.dim,
                radius: self.radius,
                feather: None,
                layer: None,
                rect: self.rect,
                strength: self.strength,
                roundness: None,
                object: None,
            },
            ItemKind::Text => EditOp::UpdateText {
                id,
                start_ms,
                end_ms,
                text: self.text,
                sub: self.sub,
                kind: None,
                style: None,
                pos: self.pos,
                offset: None,
                size: self.size,
                anim_in: None,
                anim_out: None,
                in_ms: None,
                out_ms: None,
                easing: None,
                layer: None,
            },
            ItemKind::Caption => EditOp::UpdateCaption {
                id,
                start_ms,
                end_ms,
                text: self.text,
            },
            ItemKind::Cut => EditOp::UpdateCut {
                id,
                start_ms,
                end_ms,
            },
            ItemKind::Speed => EditOp::UpdateSpeed {
                id,
                start_ms,
                end_ms,
                factor: self.factor,
            },
            ItemKind::Trim => return None,
        })
    }
}

pub fn remove(kind: ItemKind, id: &str) -> EditOp {
    let id = id.to_string();
    match kind {
        ItemKind::Zoom => EditOp::RemoveZoom { id },
        ItemKind::Layout => EditOp::RemoveLayoutSeg { id },
        ItemKind::Spotlight | ItemKind::Mask | ItemKind::Highlight => EditOp::RemoveEffect { id },
        ItemKind::Text => EditOp::RemoveText { id },
        ItemKind::Caption => EditOp::RemoveCaption { id },
        ItemKind::Cut => EditOp::RemoveCut { id },
        ItemKind::Speed => EditOp::RemoveSpeed { id },
        ItemKind::Trim => EditOp::SetTrim {
            in_ms: 0,
            out_ms: 0,
        },
    }
}
