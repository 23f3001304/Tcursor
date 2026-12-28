use super::{Block, BlockKind};
use crate::ai::director::draft::time;
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::edit::made::{recipes, Made};
use crate::edit::model::{EffectKind, EffectRegion};
use crate::edit::sound::{Music, SoundItem};
use crate::sound::catalog;
use serde::Serialize;
use serde_json::json;

const MOST_PARTS: usize = 40;

pub fn name_of(v: &impl Serialize) -> String {
    let v = serde_json::to_value(v).unwrap_or_default();
    v.as_str().unwrap_or_default().to_string()
}

pub fn num(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn area(r: &[f32; 4]) -> String {
    format!(
        "[{}, {}, {}, {}]",
        num(r[0]),
        num(r[1]),
        num(r[2]),
        num(r[3])
    )
}

pub fn mark_name(kind: EffectKind) -> &'static str {
    match kind {
        EffectKind::Spotlight => "Spotlight",
        EffectKind::Blur => "Blur",
        EffectKind::Pixelate => "Pixelate",
        EffectKind::Highlight => "Highlight",
    }
}

pub fn mark_more(e: &EffectRegion) -> String {
    match (&e.object, &e.rect) {
        (Some(o), _) => format!("stays on the object {o}"),
        (None, Some(r)) => format!("box {}", area(r)),
        (None, None) => "follows the pointer".into(),
    }
}

pub fn look_more(k: &Look) -> String {
    let mut out = vec![format!("strength {}", num(k.strength))];
    if !k.set.is_empty() {
        out.push(format!(
            "set {}",
            serde_json::to_string(&k.set).unwrap_or_default()
        ));
    }
    if !k.stand.is_usual() {
        let stand = serde_json::to_string(&k.stand);
        out.push(format!("stand {}", stand.unwrap_or_default()));
    }
    if let Some(r) = &k.rect {
        out.push(format!("box {}", area(r)));
    }
    if !k.parts.is_empty() {
        out.push(format!("{} parts", k.parts.len()));
    }
    if !k.stills.is_empty() {
        let at: Vec<String> = k.stills.iter().map(|&t| time::say(t)).collect();
        out.push(format!("moments {}", at.join(", ")));
    }
    out.join(", ")
}

// What a look is for, when that is not everything.
pub fn only(k: &Look) -> String {
    let told = k.only.as_ref().map(serde_json::to_string);
    told.map_or(String::new(), |o| {
        format!(", only {}", o.unwrap_or_default())
    })
}

fn heard(s: &SoundItem, mut out: Vec<String>) -> String {
    if s.gain != 1.0 {
        out.push(format!("gain {}", num(s.gain)));
    }
    if s.muted {
        out.push("muted".into());
    }
    out.join(", ")
}

pub fn sound_more(s: &SoundItem) -> String {
    let hit = catalog::effect(&s.kind).map_or(0.0, |e| e.hit);
    let at = s.start_ms + ((s.end_ms - s.start_ms) as f32 * hit) as u32;
    let mut out = vec![
        format!("\"{}\"", s.kind),
        format!("strongest at {}", time::say(at)),
    ];
    if s.pitch != 0.0 {
        out.push(format!("pitch {}", num(s.pitch)));
    }
    heard(s, out)
}

pub fn speech_more(s: &SoundItem) -> String {
    let own = s.speech.as_deref();
    let of = own.map(|own| format!("{} says \"{}\"", own.of.voice, own.text()));
    heard(s, of.into_iter().collect())
}

// The way the model writes it: moments in seconds.
pub fn music_more(s: &SoundItem, m: &Music) -> String {
    let secs = |ms: u32| ms as f64 / 1000.0;
    let mut v = serde_json::to_value(m).unwrap_or_default();
    if !m.hits.is_empty() {
        v["hits"] = m.hits.iter().map(|&t| secs(t)).collect();
    }
    if !m.parts.is_empty() {
        let part = |p: &crate::edit::sound::PartAt| json!([secs(p.at_ms), p.part]);
        v["parts"] = m.parts.iter().map(part).collect();
    }
    heard(s, vec![format!("music {v}")])
}

// A drawing can be long, so a list of blocks only names its parts. read_edit with its id says all of it.
fn parts(art: &Art) -> String {
    let mut out: Vec<String> = Vec::new();
    if !art.like.is_empty() {
        out.push(format!("like \"{}\"", art.like));
    }
    if !art.style.is_empty() {
        out.push(format!("style \"{}\"", art.style));
    }
    if !art.data.is_empty() {
        let rows = serde_json::to_string(&art.data).unwrap_or_default();
        out.push(format!("data {rows}"));
    }
    let part = |p: &&crate::edit::art::part::Part| {
        let own = p.art.as_deref().map(|a| match a.like.is_empty() {
            true => a.say.as_str(),
            false => a.like.as_str(),
        });
        match own.unwrap_or(&p.text) {
            "" => format!("{} {}", name_of(&p.kind), p.id),
            said => format!("{} {} \"{said}\"", name_of(&p.kind), p.id),
        }
    };
    let all = art.all();
    let mut named: Vec<String> = all.iter().take(MOST_PARTS).map(part).collect();
    if all.len() > MOST_PARTS {
        named.push(format!("and {} more", all.len() - MOST_PARTS));
    }
    out.push(format!("parts {}", named.join(", ")));
    out.join(", ")
}

// What a free text, a drawing or a written effect tells about itself: the op it belongs to, its name and
// the rest.
pub fn own(k: &Look) -> Option<(&'static str, String, String)> {
    if let Some(art) = k.art.as_deref() {
        return Some(("graphic", art.say.clone(), parts(art)));
    }
    if let Some(w) = k.words.as_deref() {
        let mut rest = serde_json::to_value(w).unwrap_or_default();
        rest.as_object_mut().map(|o| o.remove("text"));
        let mut more = format!("words {rest}");
        if let Some(m) = k.made.as_deref() {
            more += &format!(", made {}, {}", brief(m), look_more(k));
        }
        return Some(("text", w.text.clone(), more));
    }
    let m = k.made.as_deref()?;
    let name = if m.name.is_empty() {
        "Own effect".into()
    } else {
        m.name.clone()
    };
    Some((
        "effect",
        name,
        format!("made {}, {}", brief(m), look_more(k)),
    ))
}

// A ready-made effect that nobody has changed is said with its key, any other one with all it consists of.
pub fn brief(m: &Made) -> String {
    if recipes::named(&m.like).is_some_and(|r| r.made == *m) {
        return format!("{{\"like\": \"{}\"}}", m.like);
    }
    serde_json::to_string(m).unwrap_or_default()
}

// One line for the model: what it is, its id, when, and what matters about it.
pub fn line(b: &Block) -> String {
    let when = match b.kind {
        BlockKind::Camera => time::say(b.from),
        // Only what is on all the time has no end.
        BlockKind::Look | BlockKind::Music if b.to == 0 => "whole video".into(),
        _ => time::say_span(b.from, b.to),
    };
    let name = match b.kind {
        BlockKind::Text | BlockKind::Caption => format!(" \"{}\"", b.name),
        BlockKind::Look if matches!(b.op(), "text" | "graphic") => format!(" \"{}\"", b.name),
        BlockKind::Cut | BlockKind::Clip | BlockKind::Camera => String::new(),
        _ => format!(" {}", b.name),
    };
    let more = if b.more.is_empty() {
        String::new()
    } else {
        format!(", {}", b.more)
    };
    format!("{} {}{name}: {when}{more}", b.op(), b.id)
}
