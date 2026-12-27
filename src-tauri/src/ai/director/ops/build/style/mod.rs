mod fields;
mod now;

pub use fields::*;
pub use now::{list, now};

use super::{known, Args, EditOp, Facts, Ops};
use crate::ai::director::ops::kinds::Field;
use crate::export::cursor::pack::packlist::{list_packs, CursorPackInfo};
use crate::settings::wallpapers::{wallpaper_by_id, WALLPAPERS};
use serde_json::{json, Map, Value};

const LAYOUTS: [&str; 5] = [
    "screen",
    "screen_only",
    "camera",
    "camera_only",
    "presenter",
];

// Puts what was given under the name the settings have for it.
fn named(a: &Args, pairs: &[(&str, &str)]) -> Map<String, Value> {
    let all = pairs.iter();
    all.filter_map(|(from, to)| Some((to.to_string(), a.raw(from)?)))
        .collect()
}

fn ground(a: &Args) -> Result<Value, String> {
    let kinds = [a.has("tone"), a.has("from") || a.has("to"), a.has("paper")];
    if kinds.iter().filter(|k| **k).count() > 1 {
        return Err("\"ground\" is one of a tone, a gradient or a paper".into());
    }
    if a.has("from") != a.has("to") {
        return Err("a gradient needs \"from\" and \"to\"".into());
    }
    let mut out = named(
        a,
        &[
            ("turn", "gradient_angle_deg"),
            ("soft", "blur"),
            ("dark", "dim"),
        ],
    );
    if let Some(c) = a.tone("tone") {
        out.extend([("kind".into(), json!("solid")), ("solid".into(), json!(c))]);
    }
    if let Some((from, to)) = a.tone("from").zip(a.tone("to")) {
        out.extend([
            ("kind".into(), json!("gradient")),
            ("gradient_from".into(), json!(from)),
            ("gradient_mid".into(), json!(a.tone("mid"))),
            ("gradient_to".into(), json!(to)),
        ]);
    }
    if let Some(key) = a.text("paper") {
        let all = WALLPAPERS.iter().map(|w| w.id);
        let w = known(&key, "paper", wallpaper_by_id(&key), all)?;
        out.extend([("kind".into(), json!("mesh")), ("mesh".into(), json!(w.id))]);
    }
    Ok(out.into())
}

fn pointer(a: &Args, packs: &[CursorPackInfo]) -> Result<Value, String> {
    let mut out = named(a, &[("size", "size"), ("bounce", "bounce_intensity")]);
    if let Some(b) = a.num("bounce") {
        out.insert("click_bounce".into(), (b > 0.0).into());
    }
    if let Some(key) = a.text("set") {
        let found = packs.iter().find(|p| p.id == key);
        let all = packs.iter().map(|p| p.id.as_str());
        out.insert(
            "pack".into(),
            known(&key, "pointer set", found, all)?.id.clone().into(),
        );
    }
    let shown = a.get::<bool>("show");
    if shown == Some(false) {
        out.insert("style".into(), "hidden".into());
    } else if shown.is_some() || a.has("set") || a.has("size") {
        out.insert("style".into(), "enhanced".into());
    }
    Ok(out.into())
}

fn subtitles(a: &Args) -> Value {
    let mut out = named(
        a,
        &[
            ("show", "enabled"),
            ("place", "position"),
            ("size", "size"),
            ("plate", "pill"),
            ("motion", "animation"),
        ],
    );
    if a.has("size") {
        out.insert("font_pct".into(), 0.into());
    }
    for (from, to) in [("tone", "text_color"), ("plate_tone", "pill_color")] {
        out.extend(a.tone(from).map(|c| (to.to_string(), json!(c))));
    }
    if let Some(c) = a.tone("mark") {
        out.extend([
            ("highlight".into(), true.into()),
            ("highlight_color".into(), json!(c)),
        ]);
    }
    out.into()
}

fn clicks(a: &Args) -> Value {
    let mut out = named(a, &[("kind", "style"), ("much", "intensity")]);
    if a.has("kind") {
        out.insert("enabled".into(), true.into());
    }
    out.extend(a.tone("tone").map(|c| ("color".to_string(), json!(c))));
    out.into()
}

pub fn style(a: &Args, f: &Facts) -> Ops {
    let part = |key: &str, of: &'static [Field]| a.part(key, of, f.dur_ms);
    let mut out = Map::new();
    if let Some(p) = part("ground", GROUND)? {
        out.insert("background".into(), ground(&p)?);
    }
    let (mut look, mut light) = (Map::new(), Map::new());
    if let Some(p) = part("window", WINDOW)? {
        let w = named(&p, &[("room", "pad"), ("corner", "screen_radius")]);
        if !w.is_empty() {
            look.extend(LAYOUTS.map(|l| (l.to_string(), w.clone().into())));
        }
        light.extend(p.raw("light").map(|v| ("window".to_string(), v)));
    }
    if let Some(p) = part("webcam", WEBCAM)? {
        f.webcam()?;
        let w = named(
            &p,
            &[
                ("shape", "cam_shape"),
                ("size", "cam_size"),
                ("corner", "cam_corner"),
            ],
        );
        let screen = look.entry("screen").or_insert(json!({}));
        screen
            .as_object_mut()
            .into_iter()
            .for_each(|s| s.extend(w.clone()));
        light.extend(p.raw("light").map(|v| ("camera".to_string(), v)));
    }
    if !light.is_empty() {
        out.insert("light".into(), light.into());
    }
    if !look.is_empty() {
        out.insert("appearance".into(), look.into());
    }
    if let Some(p) = part("pointer", POINTER)? {
        out.insert("cursor".into(), pointer(&p, &list_packs(None))?);
    }
    if let Some(p) = part("clicks", CLICKS)? {
        out.insert("clickfx".into(), clicks(&p));
    }
    if let Some(p) = part("subtitles", SUBTITLES)? {
        out.insert("captions".into(), subtitles(&p));
    }
    if let Some(p) = part("colours", COLOURS)? {
        let pairs = [
            ("kind", "preset"),
            ("light", "exposure"),
            ("contrast", "contrast"),
            ("edges", "vignette"),
        ];
        out.insert("grade".into(), named(&p, &pairs).into());
    }
    if out.is_empty() {
        return Err("\"style\" needs at least one part".into());
    }
    Ok(vec![EditOp::SetStyle { style: out.into() }])
}

#[cfg(test)]
#[path = "style_tests.rs"]
mod tests;
