use crate::edit::model::EditDoc;
use crate::export::cursor::pack::packlist::list_packs;
use crate::settings::background::BackgroundKind;
use crate::settings::wallpapers::WALLPAPERS;
use serde_json::{json, Value};

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn lit(light: f32) -> String {
    if light == 1.0 {
        String::new()
    } else {
        format!(" light {light}")
    }
}

// How the video looks now, in the words of the op.
pub fn now(doc: &EditDoc, has_webcam: bool) -> String {
    let s = &doc.settings;
    let word = |v: Value| v.as_str().unwrap_or_default().to_string();
    let (b, w) = (&s.background, &s.appearance.screen);
    let ground = match b.kind {
        BackgroundKind::Solid => format!("tone {}", hex(b.solid)),
        BackgroundKind::Gradient => format!("{} to {}", hex(b.gradient_from), hex(b.gradient_to)),
        BackgroundKind::Mesh => format!("paper {}", b.mesh),
        BackgroundKind::Image | BackgroundKind::Video => "the user's own picture".into(),
    };
    let pointer = match word(json!(s.cursor.style)).as_str() {
        "hidden" => "hidden".to_string(),
        "system" => "as recorded".to_string(),
        _ => format!("{} {}", s.cursor.pack, s.cursor.size),
    };
    let clicks = match word(json!(s.clickfx.style)).as_str() {
        kind if s.clickfx.enabled && kind != "none" => format!("{kind} {}", hex(s.clickfx.color)),
        _ => "none".to_string(),
    };
    let mut said = vec![
        format!("ground {ground}"),
        format!(
            "window room {} corner {}{}",
            w.pad,
            w.screen_radius,
            lit(s.light.window)
        ),
        format!("pointer {pointer}"),
        format!("clicks {clicks}"),
        format!("colours {}", word(json!(s.grade.preset))),
    ];
    if !doc.captions.is_empty() {
        let c = &s.captions;
        let at = word(json!(c.position));
        said.push(format!("subtitles {at} {}", word(json!(c.size))));
    }
    if has_webcam {
        said.push(format!(
            "webcam {} {}{}",
            word(json!(w.cam_shape)),
            w.cam_size,
            lit(s.light.camera)
        ));
    }
    said.join("; ")
}

// Every paper and pointer set, for `list_looks`.
pub fn list() -> String {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for w in WALLPAPERS {
        match groups.iter_mut().find(|g| g.0 == w.group) {
            Some(g) => g.1.push(w.id),
            None => groups.push((w.group, vec![w.id])),
        }
    }
    let papers: Vec<String> = groups
        .iter()
        .map(|(g, ids)| format!("{g}: {}", ids.join(", ")))
        .collect();
    let packs = list_packs(None);
    let sets: Vec<String> = packs
        .iter()
        .map(|p| format!("{} ({})", p.id, p.name))
        .collect();
    format!(
        "For the op style.\nPapers, for ground.paper:\n{}\n\nPointer sets, for pointer.set:\n{}",
        papers.join("\n"),
        sets.join(", ")
    )
}
