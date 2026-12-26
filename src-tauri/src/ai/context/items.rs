use crate::ai::plan::transcript::fmt;
use crate::edit::effect::{DEFAULT_BLUR, DEFAULT_PIXEL, STRENGTH_RANGE};
use crate::edit::model::{EditDoc, EffectKind, EffectRegion, Zoom, ZoomTarget};
use crate::edit::ops::effects::MASK_SEED_RECT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Zoom,
    Layout,
    Spotlight,
    Mask,
    Highlight,
    Text,
    Caption,
    Cut,
    Speed,
    Trim,
}

impl ItemKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Zoom => "zoom",
            Self::Layout => "layout",
            Self::Spotlight => "spotlight",
            Self::Mask => "blur",
            Self::Highlight => "highlight",
            Self::Text => "text",
            Self::Caption => "caption",
            Self::Cut => "cut",
            Self::Speed => "speed",
            Self::Trim => "trim",
        }
    }

    fn letter(self) -> &'static str {
        match self {
            Self::Zoom => "z",
            Self::Layout => "l",
            Self::Spotlight => "p",
            Self::Mask => "b",
            Self::Highlight => "h",
            Self::Text => "t",
            Self::Caption => "a",
            Self::Cut => "c",
            Self::Speed => "s",
            Self::Trim => "trim",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub handle: String,
    pub kind: ItemKind,
    pub id: String,
    pub from: u32,
    pub to: u32,
    pub picked: bool,
    what: String,
}

#[derive(Clone, Debug, Default)]
pub struct Items(Vec<Item>);

impl Items {
    pub fn of(doc: &EditDoc, dur_ms: u32, selected: &[String]) -> Self {
        let mut all: Vec<Item> = Vec::new();
        let mut add = |kind: ItemKind, id: &str, from: u32, to: u32, what: String| {
            let whole = format!("{}:{id}", kind.name());
            all.push(Item {
                handle: String::new(),
                kind,
                id: id.to_string(),
                from,
                to,
                picked: selected
                    .iter()
                    .any(|s| *s == whole || (kind != ItemKind::Caption && s == id)),
                what,
            })
        };
        for z in &doc.zooms {
            add(ItemKind::Zoom, &z.id, z.start_ms, z.end_ms, zoom(z));
        }
        for l in doc.layout.iter().filter(|l| l.layout != "screen") {
            let what = format!("layout {}", l.layout);
            add(ItemKind::Layout, &l.id, l.start_ms, l.end_ms, what);
        }
        let dim = doc.settings.clickfx.spotlight_dim;
        for e in &doc.effects {
            add(kind_of(e.kind), &e.id, e.start_ms, e.end_ms, effect(e, dim));
        }
        for t in &doc.texts {
            let what = format!(
                "{} \"{}\", place {}, size {}",
                name_of(&t.kind),
                t.text,
                name_of(&t.pos),
                name_of(&t.size)
            );
            add(ItemKind::Text, &t.id, t.start_ms, t.end_ms, what);
        }
        for c in &doc.cuts {
            add(ItemKind::Cut, &c.id, c.start_ms, c.end_ms, "cut out".into());
        }
        for s in &doc.speed {
            let what = format!("speed {}x", trimmed(s.factor));
            add(ItemKind::Speed, &s.id, s.start_ms, s.end_ms, what);
        }
        for c in &doc.captions {
            let what = format!("caption \"{}\"", c.text);
            add(ItemKind::Caption, &c.id, c.start_ms, c.end_ms, what);
        }
        let (from, to) = doc.trim.resolve(dur_ms);
        if (from, to) != (0, dur_ms) {
            add(
                ItemKind::Trim,
                "",
                from,
                to,
                "trim, only this is kept".into(),
            );
        }
        all.retain(|i| i.picked || i.kind != ItemKind::Caption);
        all.sort_by_key(|i| (i.kind.letter(), i.from));
        for n in 0..all.len() {
            let kind = all[n].kind;
            let nth = all[..=n].iter().filter(|i| i.kind == kind).count();
            all[n].handle = match kind {
                ItemKind::Trim => "trim".into(),
                _ => format!("{}{nth}", kind.letter()),
            };
        }
        all.sort_by_key(|i| i.from);
        Items(all)
    }

    pub fn find(&self, handle: &str) -> Option<&Item> {
        self.0.iter().find(|i| i.handle == handle.trim())
    }

    pub fn all(&self) -> impl Iterator<Item = &Item> {
        self.0.iter()
    }

    pub fn of_kind(&self, kind: ItemKind) -> impl Iterator<Item = &Item> {
        self.all().filter(move |i| i.kind == kind)
    }

    pub fn picked(&self) -> impl Iterator<Item = &Item> {
        self.all().filter(|i| i.picked)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn lines(&self) -> String {
        self.0
            .iter()
            .map(|i| {
                let picked = if i.picked { " (picked)" } else { "" };
                let (from, to) = (fmt(i.from), fmt(i.to));
                format!("\n{} {from}-{to}s {}{picked}", i.handle, i.what)
            })
            .collect()
    }
}

fn kind_of(k: EffectKind) -> ItemKind {
    match k {
        EffectKind::Spotlight => ItemKind::Spotlight,
        EffectKind::Blur | EffectKind::Pixelate => ItemKind::Mask,
        EffectKind::Highlight => ItemKind::Highlight,
    }
}

pub fn glide_s(z: &Zoom) -> f32 {
    z.zoom_in_ms as f32 / 1000.0
}

fn zoom(z: &Zoom) -> String {
    let aim = match z.target {
        ZoomTarget::Cursor => "follows the pointer".to_string(),
        ZoomTarget::Fixed { x, y } => format!("aimed at ({x:.2},{y:.2})"),
    };
    format!(
        "zoom, scale {}, glide {}, {aim}",
        trimmed(z.scale),
        trimmed(glide_s(z))
    )
}

pub fn effect_percent(e: &EffectRegion, default_dim: f32) -> u32 {
    let share = match e.kind {
        EffectKind::Blur | EffectKind::Pixelate => {
            let plain = if e.kind == EffectKind::Blur {
                DEFAULT_BLUR
            } else {
                DEFAULT_PIXEL
            };
            let (lo, hi) = STRENGTH_RANGE;
            (e.strength.unwrap_or(plain) - lo) / (hi - lo)
        }
        _ => e.dim.unwrap_or(default_dim),
    };
    (share.clamp(0.0, 1.0) * 100.0).round() as u32
}

fn effect(e: &EffectRegion, default_dim: f32) -> String {
    let name = match e.kind {
        EffectKind::Spotlight => "spotlight",
        EffectKind::Blur => "blur",
        EffectKind::Pixelate => "blur in blocks",
        EffectKind::Highlight => "highlight",
    };
    let strength = effect_percent(e, default_dim);
    if e.kind == EffectKind::Spotlight {
        return format!("{name}, strength {strength}, follows the pointer");
    }
    let [x, y, w, h] = e.rect.unwrap_or(MASK_SEED_RECT);
    format!("{name}, strength {strength}, over [{x:.2},{y:.2},{w:.2},{h:.2}]")
}

fn name_of(v: &impl serde::Serialize) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

fn trimmed(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
#[path = "items_tests.rs"]
pub(crate) mod tests;
