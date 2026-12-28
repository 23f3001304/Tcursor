mod says;

pub use says::{area, line, name_of};
use says::{look_more, mark_more, mark_name, music_more, num, only, own, sound_more, speech_more};

use crate::edit::model::{EditDoc, ZoomTarget};
use crate::export::looks::catalog::entry;
use crate::sound::catalog;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum BlockKind {
    Zoom,
    Cut,
    Speed,
    Clip,
    Layout,
    Text,
    Caption,
    Look,
    Mark,
    Camera,
    Sound,
    Music,
    Voice,
}

impl BlockKind {
    // The name of the op that makes such a block, and the word for several of them.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Zoom => ("zoom", "zooms"),
            Self::Cut => ("cut", "cuts"),
            Self::Speed => ("speed", "speeds"),
            Self::Clip => ("clip", "clips"),
            Self::Layout => ("layout", "layouts"),
            Self::Text => ("text", "texts"),
            Self::Caption => ("caption", "captions"),
            Self::Look => ("look", "looks"),
            Self::Mark => ("mark", "marks"),
            Self::Camera => ("camera", "camera"),
            Self::Sound => ("sound", "sounds"),
            Self::Music => ("sound", "music"),
            Self::Voice => ("sound", "narration"),
        }
    }
}

// One block of the timeline, the same few facts whatever it is.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: BlockKind,
    pub id: String,
    pub from: u32,
    pub to: u32,
    pub layer: u32,
    pub name: String,
    #[serde(skip)]
    pub more: String,
    // The op that made it, when its kind does not say so: a free text and a written effect are looks too.
    #[serde(skip)]
    pub by: Option<&'static str>,
}

impl Block {
    pub fn op(&self) -> &'static str {
        self.by.unwrap_or(self.kind.words().0)
    }

    pub fn many(&self) -> &'static str {
        match self.by {
            Some("text") => "texts",
            Some("graphic") => "graphics",
            Some("scene") => "scenes",
            _ => self.kind.words().1,
        }
    }
}

const SCENE: &str = "Scene";

pub fn blocks(doc: &EditDoc) -> Vec<Block> {
    let mut all: Vec<Block> = Vec::new();
    let mut add = |kind, id: &str, span: (u32, u32), layer, name: String, more: String| {
        all.push(Block {
            kind,
            id: id.to_string(),
            from: span.0,
            to: span.1,
            layer,
            name,
            more,
            by: None,
        })
    };
    for c in &doc.clips {
        let more = match c.transition_in_ms {
            0 => String::new(),
            t => format!(
                "dissolves in over {} s",
                crate::ai::director::draft::time::say(t)
            ),
        };
        let span = (c.src_in_ms, c.src_out_ms);
        let name = if doc.is_scene(c) { SCENE } else { "Clip" };
        add(BlockKind::Clip, &c.id, span, 0, name.into(), more);
    }
    for c in &doc.cuts {
        let span = (c.start_ms, c.end_ms);
        add(
            BlockKind::Cut,
            &c.id,
            span,
            0,
            "Cut".into(),
            "left out".into(),
        );
    }
    for s in &doc.speed {
        let name = format!("{}x", num(s.factor));
        add(
            BlockKind::Speed,
            &s.id,
            (s.start_ms, s.end_ms),
            0,
            name,
            String::new(),
        );
    }
    for z in &doc.zooms {
        let more = match z.target {
            ZoomTarget::Cursor => "follows the pointer".into(),
            ZoomTarget::Fixed { x, y } => format!("at [{}, {}]", num(x), num(y)),
        };
        let span = (z.start_ms, z.end_ms);
        add(
            BlockKind::Zoom,
            &z.id,
            span,
            z.layer,
            format!("{}x", num(z.scale)),
            more,
        );
    }
    for l in &doc.layout {
        let span = (l.start_ms, l.end_ms);
        add(
            BlockKind::Layout,
            &l.id,
            span,
            0,
            l.layout.clone(),
            String::new(),
        );
    }
    for k in &doc.looks {
        let (name, more) = match own(k) {
            Some((_, name, more)) => (name, more),
            None => {
                let name = entry(&k.look).map_or(k.look.clone(), |e| e.name.clone());
                (name, format!("\"{}\", {}", k.look, look_more(k)))
            }
        };
        let more = more + &only(k);
        // An effect that is on all the time may still know when it was a block.
        let span = if k.whole {
            (0, 0)
        } else {
            (k.start_ms, k.end_ms)
        };
        add(BlockKind::Look, &k.id, span, k.layer, name, more);
    }
    for e in &doc.effects {
        let span = (e.start_ms, e.end_ms);
        let name = mark_name(e.kind).to_string();
        add(BlockKind::Mark, &e.id, span, e.layer, name, mark_more(e));
    }
    for t in &doc.texts {
        let sub = t
            .sub
            .as_ref()
            .map_or(String::new(), |s| format!(" / \"{s}\""));
        let more = format!(
            "{}{sub}, {}, size {}, style {}",
            name_of(&t.kind),
            name_of(&t.pos),
            name_of(&t.size),
            t.style
        );
        add(
            BlockKind::Text,
            &t.id,
            (t.start_ms, t.end_ms),
            t.layer,
            t.text.clone(),
            more,
        );
    }
    for c in &doc.captions {
        let span = (c.start_ms, c.end_ms);
        add(
            BlockKind::Caption,
            &c.id,
            span,
            0,
            c.text.clone(),
            String::new(),
        );
    }
    for m in &doc.camera_moves {
        let more = format!("at [{}, {}], size {}", num(m.x), num(m.y), num(m.size));
        add(
            BlockKind::Camera,
            &m.id,
            (m.t_ms, m.t_ms),
            0,
            "Webcam".into(),
            more,
        );
    }
    for s in &doc.sounds {
        let span = if s.whole {
            (0, 0)
        } else {
            (s.start_ms, s.end_ms)
        };
        let (kind, name, more) = match s.music.as_deref() {
            None if s.is_speech() => (BlockKind::Voice, "Voice", speech_more(s)),
            Some(m) => {
                let name = catalog::style(&m.style).map_or("Music", |e| &e.name);
                (BlockKind::Music, name, music_more(s, m))
            }
            None => {
                let name = catalog::effect(&s.kind).map_or(s.kind.as_str(), |e| &e.name);
                (BlockKind::Sound, name, sound_more(s))
            }
        };
        add(kind, &s.id, span, s.layer, name.to_string(), more);
    }
    for b in all.iter_mut().filter(|b| b.kind == BlockKind::Look) {
        let look = doc.looks.iter().find(|k| k.id == b.id);
        b.by = look.and_then(own).map(|o| o.0);
    }
    for b in all.iter_mut().filter(|b| b.name == SCENE) {
        let scene = b.kind == BlockKind::Clip;
        b.by = scene.then_some("scene").or(b.by);
    }
    all
}

// The ids of all blocks and all objects.
pub fn ids(doc: &EditDoc) -> BTreeSet<String> {
    let objects = doc.objects.iter().map(|o| o.id.clone());
    blocks(doc)
        .into_iter()
        .map(|b| b.id)
        .chain(objects)
        .collect()
}
