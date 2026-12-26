use crate::edit::ops::api::EditOp;

pub const NEW_ID: &str = "$new";

pub const PRE_ROLL_MS: u32 = 300;

pub const SNAP_MS: u32 = 1_000;

pub const WHY_MAX: usize = 120;
pub const NOTE_MAX: usize = 200;
pub const ASK_MAX: usize = 500;
pub const MIN_SCALE: f32 = 1.2;
pub const MAX_SCALE: f32 = 3.0;
pub const ASKED_MAX_SCALE: f32 = 4.0;
pub const GLIDE_S: (f64, f64) = (0.1, 3.0);

pub const RENDERABLE_KINDS: [ProposalKind; 11] = [
    ProposalKind::Zoom,
    ProposalKind::Layout,
    ProposalKind::Spotlight,
    ProposalKind::Trim,
    ProposalKind::Cut,
    ProposalKind::Speed,
    ProposalKind::Text,
    ProposalKind::Blur,
    ProposalKind::Highlight,
    ProposalKind::Remove,
    ProposalKind::Change,
];

#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Zoom,
    Layout,
    Spotlight,
    Trim,
    Cut,
    Speed,
    Text,
    Blur,
    Highlight,
    Remove,
    Change,
}

impl ProposalKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Zoom => "zoom",
            Self::Layout => "layout",
            Self::Spotlight => "spotlight",
            Self::Trim => "trim",
            Self::Cut => "cut",
            Self::Speed => "speed",
            Self::Text => "text",
            Self::Blur => "blur",
            Self::Highlight => "highlight",
            Self::Remove => "remove",
            Self::Change => "change",
        }
    }

    pub(crate) fn parse(s: &str) -> Option<Self> {
        let s = s.trim().to_lowercase();
        RENDERABLE_KINDS.into_iter().find(|k| k.name() == s)
    }

    pub fn needs_asking(self) -> bool {
        matches!(
            self,
            Self::Text | Self::Blur | Self::Highlight | Self::Remove | Self::Change
        )
    }
}

#[derive(serde::Deserialize, Clone, Debug, Default, PartialEq)]
pub struct AiAsk {
    pub text: String,
    #[serde(default)]
    pub at_ms: u32,
    #[serde(default)]
    pub selected: Vec<String>,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct AiProposal {
    pub id: String,
    pub kind: ProposalKind,
    pub why: String,
    pub at_ms: u32,
    pub dur_ms: u32,
    pub rect: Option<[f32; 4]>,
    pub ops: Vec<EditOp>,
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct AiRun {
    pub model: String,
    pub vision: bool,
    pub frames: usize,
    pub elapsed_ms: u64,
    pub proposals: Vec<AiProposal>,
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct ClickAt {
    pub t_ms: u32,
    pub x: f32,
    pub y: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kinds_name_is_its_wire_name_both_ways() {
        for k in RENDERABLE_KINDS {
            assert_eq!(serde_json::to_value(k).unwrap(), k.name());
            assert_eq!(ProposalKind::parse(&k.name().to_uppercase()), Some(k));
        }
        assert_eq!(ProposalKind::parse("add_music"), None);
    }

    #[test]
    fn an_ask_needs_only_its_words() {
        let a: AiAsk = serde_json::from_str(r#"{"text":"add a title"}"#).unwrap();
        assert_eq!((a.at_ms, a.selected.len()), (0, 0));
    }
}
