use crate::ai::context::items::ItemKind;
use crate::ai::plan::field::Field::{self, *};
use crate::ai::plan::schema::ProposalKind;

pub struct Shape {
    pub kind: ProposalKind,
    pub needs: &'static [Field],
    pub may: &'static [Field],
    pub what: &'static str,
}

pub const SHAPES: [Shape; 9] = [
    Shape {
        kind: ProposalKind::Zoom,
        needs: &[From, To],
        may: &[Rect, Scale],
        what: "add a zoom on what the viewer should look at",
    },
    Shape {
        kind: ProposalKind::Layout,
        needs: &[From, To, Layout],
        may: &[],
        what: "show the webcam large while the person talks to the camera",
    },
    Shape {
        kind: ProposalKind::Spotlight,
        needs: &[From, To, Rect],
        may: &[],
        what: "darken everything except the area around the pointer",
    },
    Shape {
        kind: ProposalKind::Cut,
        needs: &[From, To],
        may: &[],
        what: "take a part of the video itself out, so it gets shorter; one edit for each part",
    },
    Shape {
        kind: ProposalKind::Speed,
        needs: &[From, To, Factor],
        may: &[],
        what: "play a stretch faster or slower",
    },
    Shape {
        kind: ProposalKind::Trim,
        needs: &[From, To],
        may: &[],
        what: "keep only this stretch and lose everything outside it; never to take a part out",
    },
    Shape {
        kind: ProposalKind::Text,
        needs: &[From, To, Style, Words],
        may: &[Sub, Place, Size],
        what: "put words on the picture",
    },
    Shape {
        kind: ProposalKind::Blur,
        needs: &[From, To, Rect],
        may: &[Strength],
        what: "hide something private",
    },
    Shape {
        kind: ProposalKind::Highlight,
        needs: &[From, To, Rect],
        may: &[Strength],
        what: "darken everything except one box on the screen",
    },
];

pub fn changeable(kind: ItemKind) -> &'static [Field] {
    match kind {
        ItemKind::Zoom => &[From, To, Scale, Glide, Rect],
        ItemKind::Layout => &[From, To, Layout],
        ItemKind::Spotlight => &[From, To, Strength],
        ItemKind::Mask | ItemKind::Highlight => &[From, To, Rect, Strength],
        ItemKind::Text => &[From, To, Words, Place, Size],
        ItemKind::Caption => &[Words],
        ItemKind::Cut => &[From, To],
        ItemKind::Speed => &[From, To, Factor],
        ItemKind::Trim => &[],
    }
}
