use super::{edit, span, Args, Facts, Ops};
use crate::ai::director::draft::time::{say, to_ms};
use crate::ai::director::ops::kinds::{may, must, Field, Kind};
use crate::ai::director::ops::near::or_near;
use crate::edit::ops::api::EditOp;
use crate::edit::sound::{SoundItem, MUSIC};
use crate::edit::speech::SPEECH;
use crate::sound::catalog::{self, catalog, Entry};
use crate::sound::music::theory::Key;
use serde_json::{json, Map, Value};

pub const FIELDS: [Field; 13] = [
    must("kind", Kind::Words(40), "An effect, such as whoosh, or music."),
    may("at", Kind::At, "Effects: the moment on which it is strongest. This is the way to place one."),
    may("secs", Kind::Num(0.05, 60.0), "Effects: how long, when not as usual."),
    may("from", Kind::At, "Music, and effects that fill a stretch, such as typing."),
    may("to", Kind::At, ""),
    may("whole", Kind::Flag, "Music: the whole video. So it is without from and to."),
    may("music", Kind::Settings, "As in {\"style\": \"warm\", \"hits\": [12.4], \"parts\": [[0, \"intro\"], [12.4, \"main\"]]}. null lets the style choose."),
    may("gain", Kind::Num(0.0, 2.0), "1 is as it was made, 0.5 half as strong."),
    may("pitch", Kind::Num(-12.0, 12.0), "Effects: half tones up or down."),
    may("strength", Kind::Num(0.0, 1.0), "Effects: 0.6 when left out. How hard, not how loud."),
    may("take", Kind::Count(99), "Another number is the same sound, made a little differently."),
    may("fade_in", Kind::Num(0.0, 20.0), "Seconds."),
    may("fade_out", Kind::Num(0.0, 20.0), "Seconds."),
];

const PACE: (f64, f64) = (50.0, 200.0);
const MUSIC_ONLY: [&str; 2] = ["whole", "music"];
const SOUND_ONLY: [&str; 8] = [
    "at", "secs", "pitch", "strength", "kind", "take", "whole", "music",
];
const EFFECT_ONLY: [&str; 5] = ["at", "secs", "pitch", "strength", "kind"];

fn effect(key: &str) -> Result<&'static Entry, String> {
    if key == SPEECH {
        return Err("The tool speak says something".into());
    }
    catalog::effect(key).ok_or_else(|| {
        let all = catalog().effects.iter().map(|e| e.key.as_str());
        let near = or_near(key, all.chain([MUSIC]));
        format!("There is no sound \"{key}\".{near} how_to sound has the list")
    })
}

fn unfit(a: &Args, of: &[&str], what: &str) -> Result<(), String> {
    match of.iter().find(|k| a.has(k)) {
        Some(k) => Err(format!("\"{k}\" is not for {what}")),
        None => Ok(()),
    }
}

// Where an effect lies when its strongest moment is `at`. Too early in the film it gets shorter instead.
fn around(at: u32, len: u32, e: &Entry) -> (u32, u32) {
    let before = (len as f32 * e.hit).round() as u32;
    if before <= at {
        return (at - before, at - before + len);
    }
    let least = (e.least * 1000.0).round() as u32;
    (0, ((at as f32 / e.hit) as u32).max(least))
}

fn length(a: &Args, e: &Entry) -> Result<Option<u32>, String> {
    let Some(secs) = a.num("secs") else {
        return Ok(None);
    };
    if !(e.least..=e.most).contains(&secs) {
        let (least, most) = (e.least, e.most);
        return Err(format!("{} lasts from {least} to {most} s", e.key));
    }
    Ok(Some((secs * 1000.0).round() as u32))
}

// What effects and music have in common.
fn common(a: &Args) -> Value {
    let ms = |key| a.num(key).map(|v| (v * 1000.0).round() as u32);
    json!({
        "gain": a.num("gain"), "take": a.get::<u32>("take"),
        "fade_in_ms": ms("fade_in"), "fade_out_ms": ms("fade_out"),
    })
}

fn sent(op: &str, parts: [Value; 2]) -> Result<EditOp, String> {
    let all = parts.iter().filter_map(Value::as_object).flatten();
    let mut v: Map<String, Value> = all.map(|(k, v)| (k.clone(), v.clone())).collect();
    v.retain(|_, v| !v.is_null());
    v.insert("op".into(), op.into());
    edit(Value::Object(v))
}

fn moment(v: &Value, dur_ms: u32) -> Result<u32, String> {
    let ms = v.as_f64().and_then(to_ms).filter(|ms| *ms <= dur_ms);
    ms.ok_or_else(|| {
        format!(
            "{v} must be a time in seconds before the end at {}",
            say(dur_ms)
        )
    })
}

fn list<T>(
    v: &Value,
    key: &str,
    one: impl Fn(&Value) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let all = v.as_array().ok_or(format!("\"{key}\" must be a list"))?;
    all.iter()
        .map(one)
        .collect::<Result<_, _>>()
        .map_err(|e| format!("\"{key}\": {e}"))
}

fn part(v: &Value, dur_ms: u32) -> Result<Value, String> {
    let known = ["intro", "build", "main", "break", "end"];
    let name = v[1].as_str().filter(|n| known.contains(n));
    let name = name.ok_or(format!(
        "each part is [seconds, one of {}]",
        known.join(", ")
    ))?;
    Ok(json!({"at_ms": moment(&v[0], dur_ms)?, "part": name}))
}

// INVARIANT: the edit drops music that makes no sense without a word, so every part is checked here and the
// reason is given back. Moments become milliseconds, and `null` lets the style choose again.
fn music(with: &Map<String, Value>, dur_ms: u32) -> Result<Value, String> {
    let mut out = Map::new();
    for (key, v) in with {
        let good = match key.as_str() {
            "style" => {
                let name = v.as_str().unwrap_or_default();
                let all = || catalog().styles.iter().map(|s| s.key.as_str());
                if catalog::style(name).is_none() {
                    let every: Vec<&str> = all().collect();
                    return Err(format!("the styles of music are {}", every.join(", ")));
                }
                v.clone()
            }
            _ if v.is_null() => Value::Null,
            "bpm" => match v.as_f64() {
                Some(b) if (PACE.0..=PACE.1).contains(&b) => v.clone(),
                _ => return Err(format!("\"bpm\" goes from {} to {}", PACE.0, PACE.1)),
            },
            "key" => match v.as_str().and_then(Key::read) {
                Some(_) => v.clone(),
                None => return Err("\"key\" is a key such as \"D minor\"".into()),
            },
            "energy" => json!(list(v, key, |x| x
                .as_f64()
                .filter(|x| (0.0..=1.0).contains(x))
                .ok_or("only numbers from 0 to 1".to_string()))?),
            "hits" => json!(list(v, key, |x| moment(x, dur_ms))?),
            "parts" => json!(list(v, key, |x| part(x, dur_ms))?),
            _ => {
                return Err(format!(
                    "music has no \"{key}\". It has style, bpm, key, energy, hits and parts"
                ))
            }
        };
        out.insert(key.clone(), good);
    }
    Ok(Value::Object(out))
}

fn one_at_a_time(f: &Facts, id: Option<&str>, span: Option<(u32, u32)>) -> Result<(), String> {
    let others = f.doc.sounds.iter().filter(|s| s.is_music() && !s.muted);
    let mut others = others.filter(|s| Some(s.id.as_str()) != id);
    let meets = |s: &SoundItem| match span {
        Some((from, to)) => s.whole || (s.start_ms < to && s.end_ms > from),
        None => true,
    };
    match others.find(|s| meets(s)) {
        Some(s) => Err(format!(
            "There is music already: {}. Change that one, or remove it first",
            s.id
        )),
        None => Ok(()),
    }
}

pub fn sound(a: &Args, f: &Facts) -> Ops {
    let kind = a.text("kind").unwrap_or_default();
    if kind == MUSIC {
        unfit(a, &EFFECT_ONLY[..4], "music")?;
        let with = a.get::<Map<String, Value>>("music").unwrap_or_default();
        if !with.contains_key("style") {
            return Err(
                "music needs {\"style\": ..} in \"music\". how_to sound says which one fits".into(),
            );
        }
        let place = match a.has("from") || a.has("to") {
            true if a.get("whole") != Some(true) => Some(span(a)?),
            _ => None,
        };
        one_at_a_time(f, None, place)?;
        let (start_ms, end_ms) = place.unwrap_or((0, f.dur_ms));
        let own = json!({
            "kind": MUSIC, "start_ms": start_ms, "end_ms": end_ms, "whole": place.is_none(),
            "music": music(&with, f.dur_ms)?,
        });
        return Ok(vec![sent("add_sound", [own, common(a)])?]);
    }
    let e = effect(&kind)?;
    unfit(a, &MUSIC_ONLY, "an effect")?;
    let usual = (e.secs * 1000.0).round() as u32;
    let (start_ms, end_ms) = match a.ms("at") {
        Some(at) => around(at, length(a, e)?.unwrap_or(usual), e),
        None => span(a).map_err(|_| "it needs \"at\", the moment on which it is strongest")?,
    };
    let own = json!({
        "kind": kind, "start_ms": start_ms, "end_ms": end_ms,
        "pitch": a.num("pitch"), "strength": a.num("strength"),
    });
    Ok(vec![sent("add_sound", [own, common(a)])?])
}

pub fn change(a: &Args, id: &str, f: &Facts) -> Result<EditOp, String> {
    let old = f
        .doc
        .sounds
        .iter()
        .find(|s| s.id == id)
        .ok_or("it is gone")?;
    if old.is_music() {
        unfit(a, &EFFECT_ONLY, "music")?;
        let moved = a.has("from") || a.has("to");
        let whole = a.get("whole").or(moved.then_some(false));
        if old.whole && whole == Some(false) && span(a).is_err() {
            return Err("give \"from\" and \"to\" with \"whole\": false".into());
        }
        let place = (
            a.ms("from").unwrap_or(old.start_ms),
            a.ms("to").unwrap_or(old.end_ms),
        );
        one_at_a_time(f, Some(id), (!whole.unwrap_or(old.whole)).then_some(place))?;
        let with = a.get::<Map<String, Value>>("music").unwrap_or_default();
        let own = json!({
            "id": id, "start_ms": a.ms("from"), "end_ms": a.ms("to"), "whole": whole,
        });
        let mut more = common(a);
        if !with.is_empty() {
            more["music"] = music(&with, f.dur_ms)?;
        }
        return sent("update_sound", [own, more]);
    }
    if let Some(own) = &old.speech {
        unfit(
            a,
            &SOUND_ONLY,
            "something that was said. speak says it again, with its id",
        )?;
        // It begins elsewhere and keeps its length. Only a new end by itself leaves words away.
        let start = a.ms("from");
        let end = a.ms("to").or(start.map(|t| t + own.long_ms()));
        let own = json!({"id": id, "start_ms": start, "end_ms": end});
        return sent("update_sound", [own, common(a)]);
    }
    unfit(a, &MUSIC_ONLY, "an effect")?;
    let e = effect(&a.text("kind").unwrap_or(old.kind.clone()))?;
    let len = length(a, e)?;
    let now = old.end_ms - old.start_ms;
    let (from, to) = match (a.ms("at"), len) {
        (Some(at), _) => {
            let (from, to) = around(at, len.unwrap_or(now), e);
            (Some(from), Some(to))
        }
        (None, Some(len)) => (None, Some(a.ms("from").unwrap_or(old.start_ms) + len)),
        _ => (a.ms("from"), a.ms("to")),
    };
    let own = json!({
        "id": id, "kind": a.text("kind"), "start_ms": from, "end_ms": to,
        "pitch": a.num("pitch"), "strength": a.num("strength"),
    });
    sent("update_sound", [own, common(a)])
}

#[cfg(test)]
#[path = "sound_tests.rs"]
mod tests;
