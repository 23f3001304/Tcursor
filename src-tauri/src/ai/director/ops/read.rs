use super::kinds::{round, Field, Kind, OpSpec};
use super::table::{spec, CHANGE, OPS};
use crate::ai::director::draft::time::{say, to_ms};
use crate::shoot::steps::Step;
use serde_json::{Map, Value};

// The fields of one op after every check. Asking for one that was not given is `None`.
#[derive(Debug, Default)]
pub struct Args(Map<String, Value>);

const END_SLACK_MS: u32 = 50;
const SHORTEST_MS: u32 = 100;

pub fn near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let word = word.to_lowercase().replace([' ', '_'], "-");
    let parts: Vec<&str> = word.split('-').filter(|p| p.len() > 2).collect();
    let mut found: Vec<(usize, &str)> = all
        .filter_map(|k| {
            let shared = parts.iter().filter(|p| k.contains(**p)).count();
            let same_start = k
                .chars()
                .zip(word.chars())
                .take_while(|(a, b)| a == b)
                .count();
            (shared > 0 || same_start > 2).then_some((shared * 10 + same_start, k))
        })
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().take(3).map(|f| f.1).collect()
}

pub fn or_near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> String {
    match near(word, all) {
        v if v.is_empty() => String::new(),
        v => format!(" Did you mean {}?", v.join(" or ")),
    }
}

fn at(v: &Value, key: &str, dur_ms: u32) -> Result<(), String> {
    let ms = v
        .as_f64()
        .and_then(to_ms)
        .ok_or_else(|| format!("\"{key}\" must be a time in seconds, 0 or later"))?;
    if ms > dur_ms.saturating_add(END_SLACK_MS) {
        return Err(format!(
            "\"{key}\" is {} but the recording ends at {}",
            say(ms),
            say(dur_ms)
        ));
    }
    Ok(())
}

fn numbers(v: &Value, n: usize, lo: f64, hi: f64) -> bool {
    let inside = |x: &Value| x.as_f64().is_some_and(|x| (lo..=hi).contains(&x));
    v.as_array()
        .is_some_and(|a| a.len() == n && a.iter().all(inside))
}

fn some(v: &Value, most: usize, each: impl Fn(&Value) -> bool) -> bool {
    v.as_array()
        .is_some_and(|a| !a.is_empty() && a.len() <= most && a.iter().all(each))
}

fn area(v: &Value) -> bool {
    let of = |i: usize| v[i].as_f64().unwrap_or(0.0);
    numbers(v, 4, 0.0, 1.0)
        && of(2) >= 0.01
        && of(3) >= 0.01
        && of(0) + of(2) <= 1.001
        && of(1) + of(3) <= 1.001
}

fn words(v: &Value, most: usize) -> bool {
    v.as_str()
        .is_some_and(|s| !s.trim().is_empty() && s.chars().count() <= most)
}

fn tone(v: &Value) -> Option<[u8; 3]> {
    let c = crate::export::looks::core::opts::rgb(v.as_str()?)?;
    Some(c.map(|v| (v * 255.0).round() as u8))
}

const AREA: &str = "[x, y, width, height], each from 0 to 1, all inside the screen";

fn check(f: &Field, v: &Value, dur_ms: u32) -> Result<(), String> {
    let key = f.key;
    let ok = |good: bool, what: String| match good {
        true => Ok(()),
        false => Err(format!("\"{key}\" must be {what}")),
    };
    let strings = |v: &Value| v.as_array().is_some_and(|a| a.iter().all(Value::is_string));
    match f.kind {
        Kind::At => at(v, key, dur_ms),
        Kind::Num(lo, hi) => {
            let (lo, hi) = (round(lo), round(hi));
            let good = v.as_f64().is_some_and(|x| (lo..=hi).contains(&x));
            ok(good, format!("a number from {lo} to {hi}"))
        }
        Kind::Count(most) => {
            let good = v.as_u64().is_some_and(|x| x <= most as u64);
            ok(good, format!("a whole number from 0 to {most}"))
        }
        Kind::Flag => ok(v.is_boolean(), "true or false".into()),
        Kind::Pick(of) => {
            let good = v.as_str().is_some_and(|s| of.contains(&s));
            ok(good, format!("one of {}", of.join(", ")))
        }
        Kind::Words(most) => ok(words(v, most), format!("words, at most {most} letters")),
        Kind::Texts(most, long) => {
            let what = format!("a list of one to {most} texts, each at most {long} letters");
            ok(some(v, most, |v| words(v, long)), what)
        }
        Kind::Spot => ok(
            numbers(v, 2, 0.0, 1.0),
            "[x, y], both from 0 to 1. 0, 0 is the top left".into(),
        ),
        Kind::Shift => ok(
            numbers(v, 2, -0.5, 0.5),
            "[x, y], both from -0.5 to 0.5".into(),
        ),
        Kind::Area => ok(area(v), AREA.into()),
        Kind::Areas(most) => ok(
            some(v, most, area),
            format!("one to {most} boxes, each {AREA}"),
        ),
        Kind::Moments(most) => {
            let good = some(v, most, |_| true);
            ok(good, format!("one to {most} times in seconds"))?;
            v.as_array()
                .into_iter()
                .flatten()
                .try_for_each(|t| at(t, key, dur_ms))
        }
        Kind::Id => ok(v.is_string(), "the id of a block, such as \"z0\"".into()),
        Kind::Ids => ok(strings(v), "a list of ids, such as [\"z0\"]".into()),
        Kind::Settings => ok(
            v.is_object(),
            "an object, such as {\"side\": \"left\"}".into(),
        ),
        Kind::Tone => ok(tone(v).is_some(), "a colour as #rrggbb".into()),
        Kind::Part(of) => fields(v, key, of, true, dur_ms).map(drop),
        Kind::Steps(most) => {
            let all: Result<Vec<Step>, _> = serde_json::from_value(v.clone());
            let good = all.as_ref().is_ok_and(|a| (1..=most).contains(&a.len()));
            let why = all.err().map(|e| format!(" ({e})")).unwrap_or_default();
            ok(good, format!("a list of one to {most} steps{why}"))
        }
        Kind::Ops(most) => ok(some(v, most, |_| true), format!("one to {most} ops")),
    }
}

// A time that is a hair past the end, as a rounded length is, means the end.
fn inside(f: &Field, v: &Value, dur_ms: u32) -> Value {
    let last = dur_ms as f64 / 1000.0;
    match f.kind {
        Kind::At => v.as_f64().unwrap_or(0.0).min(last).into(),
        Kind::Moments(_) => {
            let all = v.as_array().into_iter().flatten();
            all.map(|t| t.as_f64().unwrap_or(0.0).min(last)).collect()
        }
        _ => v.clone(),
    }
}

fn op_of(v: &Value) -> Result<&'static OpSpec, String> {
    let name = v["do"]
        .as_str()
        .ok_or("every op needs \"do\" with its name")?;
    spec(name).ok_or_else(|| {
        let all: Vec<&str> = OPS.iter().map(|o| o.name).collect();
        format!("There is no op \"{name}\". The ops are {}", all.join(", "))
    })
}

// Reads an object against the fields it may have. In a `change` every one of them is optional.
pub fn fields(
    v: &Value,
    what: &str,
    known: &'static [Field],
    change: bool,
    dur_ms: u32,
) -> Result<Args, String> {
    let given = v.as_object().ok_or("this must be an object")?;
    let mut out = Map::new();
    for (key, value) in given {
        if key == "do" || (change && key == "id") {
            continue;
        }
        let Some(f) = known.iter().find(|f| f.key == key) else {
            let keys: Vec<&str> = known.iter().map(|f| f.key).collect();
            return Err(format!(
                "\"{what}\" has no field \"{key}\". It has {}",
                keys.join(", ")
            ));
        };
        if value.is_null() && !f.must {
            continue;
        }
        check(f, value, dur_ms)?;
        out.insert(key.clone(), inside(f, value, dur_ms));
    }
    if change && out.is_empty() {
        return Err("a change needs at least one field that changes".into());
    }
    let missing = |f: &&Field| f.must && !change && !out.contains_key(f.key);
    if let Some(f) = known.iter().find(missing) {
        return Err(format!("\"{what}\" needs \"{}\"", f.key));
    }
    let args = Args(out);
    if let (Some(a), Some(b)) = (args.ms("from"), args.ms("to")) {
        if b < a + SHORTEST_MS {
            return Err(format!(
                "\"to\" must be later than \"from\", by {} s at least",
                say(SHORTEST_MS)
            ));
        }
    }
    Ok(args)
}

pub fn read(v: &Value, dur_ms: u32) -> Result<(&'static OpSpec, Args), String> {
    let spec = op_of(v)?;
    if spec.name == CHANGE {
        let id = v["id"]
            .as_str()
            .ok_or("\"change\" needs \"id\", the block that changes")?;
        return Ok((spec, Args(Map::from_iter([("id".into(), id.into())]))));
    }
    Ok((spec, fields(v, spec.name, spec.fields, false, dur_ms)?))
}

impl Args {
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    pub fn ms(&self, key: &str) -> Option<u32> {
        self.0.get(key)?.as_f64().and_then(to_ms)
    }
    pub fn num(&self, key: &str) -> Option<f32> {
        self.0.get(key)?.as_f64().map(|v| v as f32)
    }
    // Everything else, straight into the type the edit wants.
    pub fn get<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_value(self.0.get(key)?.clone()).ok()
    }
    pub fn raw(&self, key: &str) -> Option<Value> {
        self.0.get(key).cloned()
    }
    pub fn tone(&self, key: &str) -> Option<[u8; 3]> {
        self.0.get(key).and_then(tone)
    }
    // A field that is an object with fields of its own.
    pub fn part(
        &self,
        key: &str,
        of: &'static [Field],
        dur_ms: u32,
    ) -> Result<Option<Args>, String> {
        let given = self.0.get(key);
        given.map(|v| fields(v, key, of, true, dur_ms)).transpose()
    }
    pub fn text(&self, key: &str) -> Option<String> {
        self.get(key)
    }
    pub fn moments(&self, key: &str) -> Option<Vec<u32>> {
        let all = self.0.get(key)?.as_array()?;
        Some(
            all.iter()
                .filter_map(|v| v.as_f64().and_then(to_ms))
                .collect(),
        )
    }
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
