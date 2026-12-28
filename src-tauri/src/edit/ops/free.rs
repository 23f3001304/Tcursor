use crate::edit::look::{Look, DEFAULT_STRENGTH};
use crate::edit::model::EditDoc;
use crate::edit::ops::ids::next_look_id;
use crate::edit::ops::looks::taken;
use crate::edit::ops::region::auto_layer;
use crate::edit::text::{TextAnchor, TextAnim, TextItem};
use crate::edit::words::ink::{Plate, WHITE};
use crate::edit::words::{patched, Words, FREE_TEXT};
use crate::export::fx::text::text_style::{style_of, Fill};
use crate::export::fx::text::textlayout::{anchor_frac, slide_dir, MARGIN, SUB_RATIO};
use crate::export::looks::ink::free::draw::beside;
use crate::export::looks::ink::free::measure::area;
use crate::export::looks::ink::free::Ground;
use crate::export::types::{Aspect, Layout};
use crate::settings::interface::InterfaceSettings;
use serde_json::{json, Value};

const HOW_FAR: f32 = 0.7;
const LINE_PAD: f32 = 0.4;

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

// The finished picture's size. One that takes the recording's own shape counts as a wide one.
fn page(a: Aspect) -> [f32; 2] {
    let mut l = Layout::default();
    l.apply_aspect(a, 1920, 1080);
    [l.out_w as f32, l.out_h as f32]
}

fn hidden(anim: TextAnim, at: TextAnchor) -> Value {
    let (x, y) = slide_dir(at);
    match anim {
        TextAnim::Slide => json!({"alpha": 0, "x": x * HOW_FAR, "y": y * HOW_FAR}),
        TextAnim::Pop => json!({"alpha": 0, "size": 0.86}),
        TextAnim::Fade | TextAnim::Typewriter => json!({"alpha": 0}),
    }
}

fn step(anim: TextAnim, ms: u32) -> Value {
    let secs = ms as f32 / 1000.0;
    match anim {
        TextAnim::Typewriter => json!({"by": "letter", "secs": 0.01, "spread": secs}),
        TextAnim::Pop => json!({"by": "all", "secs": secs, "spread": 0, "ease": "over"}),
        _ => json!({"by": "all", "secs": secs, "spread": 0}),
    }
}

fn stars(text: &str) -> String {
    text.trim().replace(['*', '{', '}'], "")
}

fn recipe(t: &TextItem, page: [f32; 2], tone: &str) -> Value {
    let sub = t.sub.as_deref().map(stars).filter(|s| !s.is_empty());
    let sub = sub.map_or(String::new(), |s| format!("\n*{s}*"));
    let mut leave = step(t.anim_out, t.out_ms);
    leave["end"] = true.into();
    leave["to"] = hidden(t.anim_out, t.pos);
    let side = ["left", "middle", "right"][(anchor_frac(t.pos).0 * 2.0) as usize];
    let style = style_of(&t.style);
    let back = match (style.plate, style.rule) {
        (true, _) => json!({"kind": "all", "tone": "#000000", "alpha": style.plate_alpha}),
        (_, true) => json!({"kind": "side", "tone": tone, "alpha": 1, "round": 0, "pad": LINE_PAD}),
        _ => json!({"kind": "none"}),
    };
    let ink = if style.fill == Fill::Accent {
        tone
    } else {
        WHITE
    };
    json!({
        "text": stars(&t.text) + &sub,
        "face": {"size": t.size.frac() * page[1] / page[0].min(page[1]), "side": side},
        "accent": {"size": SUB_RATIO, "weight": 500},
        "ink": {"tones": [ink], "shadow": if style.shadow { 0.5 } else { 0.0 }},
        "back": back,
        "from": hidden(t.anim_in, t.pos),
        "steps": [step(t.anim_in, t.in_ms), leave],
    })
}

// The older text as a free one, at the same place.
fn freed(t: &TextItem, page: [f32; 2], tone: &str) -> Option<Words> {
    let mut w = patched(&Words::default(), &recipe(t, page, tone)).ok()?;
    let len = t.end_ms.saturating_sub(t.start_ms) as f32 / 1000.0;
    let [l, top, r, b] = area(&w, &Ground::flat(&w, page, page), len);
    let (ax, ay) = anchor_frac(t.pos);
    let line = beside(w.face.size * page[0].min(page[1]) / page[0], LINE_PAD);
    let line = if w.back.kind == Plate::Side {
        line[0]
    } else {
        0.0
    };
    let edge = [MARGIN * page[1] / page[0] + line, MARGIN];
    let along = |a: f32, half: f32, edge: f32| match a {
        a if a < 0.25 => edge + half,
        a if a > 0.75 => 1.0 - edge - half,
        _ => 0.5,
    };
    w.spot.at = [
        along(ax, (r - l) / 2.0, edge[0]) + t.offset[0],
        along(ay, (b - top) / 2.0, edge[1]) + t.offset[1],
    ];
    Some(w)
}

pub fn text_to_free(doc: &mut EditDoc, id: &str, tone: Option<String>) {
    let page = page(doc.aspect);
    let Some(i) = doc.texts.iter().position(|t| t.id == id) else {
        return;
    };
    let tone = tone.unwrap_or_else(|| hex(InterfaceSettings::default().accent));
    let Some(words) = freed(&doc.texts[i], page, &tone) else {
        return;
    };
    let t = doc.texts.remove(i);
    let layer = auto_layer(&taken(doc), t.start_ms, t.end_ms);
    doc.looks.push(Look {
        id: next_look_id(doc),
        look: FREE_TEXT.into(),
        start_ms: t.start_ms,
        end_ms: t.end_ms,
        whole: false,
        strength: DEFAULT_STRENGTH,
        set: Default::default(),
        rect: None,
        parts: Vec::new(),
        stills: Vec::new(),
        words: Some(Box::new(words)),
        made: None,
        art: None,
        stand: Default::default(),
        only: None,
        layer,
        flush: (false, false),
    });
}

#[cfg(test)]
#[path = "free_tests.rs"]
mod tests;
