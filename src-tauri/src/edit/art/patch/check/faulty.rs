use crate::edit::art::num::Num;
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use serde_json::{json, Value};

const EASES: &str = "smooth, even, in, out, snap, over, spring, bounce or ticks";

// Which part could not be read, and why.
pub fn faulty(all: &Value, e: serde_json::Error) -> String {
    fn first(parts: &Value) -> Option<String> {
        for (i, p) in parts.as_array()?.iter().enumerate() {
            if let Some(why) = first(&p["parts"]) {
                return Some(why);
            }
            let mut own = p.clone();
            own.as_object_mut()?.remove("parts");
            let Err(e) = serde_json::from_value::<Part>(own.clone()) else {
                continue;
            };
            let mut name = p["id"]
                .as_str()
                .map_or(format!("parts[{i}]"), str::to_string);
            let bad = |v: Value| serde_json::from_value::<Part>(v).is_err();
            let keys = own.as_object()?;
            if let Some((key, v)) = keys.iter().find(|(k, v)| bad(json!({ k.as_str(): v }))) {
                name = format!("{name}.{key}");
                let inner = v.as_object().and_then(|o| {
                    o.iter()
                        .find(|(k, v)| bad(json!({ key.as_str(): { k.as_str(): v } })))
                });
                if let Some((k, _)) = inner {
                    name = format!("{name}.{k}");
                }
            }
            return Some(format!("\"{name}\": {}", plain(&e.to_string())));
        }
        None
    }
    // What the reader says about a value that can be written in several ways helps nobody.
    fn plain(why: &str) -> String {
        match why.contains("untagged enum") {
            true if why.contains("Fill") => {
                "a colour, or {\"tones\": [\"accent\", \"#fff\"], \"turn\": 90}".into()
            }
            true => format!(
                "a number, a formula in quotes, or keys as [second, value, ease]; ease is {EASES}"
            ),
            false => why.into(),
        }
    }
    // The rows of a table can be written in several ways, so what is wrong with one is said by example.
    fn row(data: &Value) -> Option<String> {
        const ROW: &str = "a row is [\"May\", 12], \"May\", or {\"name\": \"May\", \"value\": 12, \"more\": [14], \"note\": \"\", \"icon\": \"\", \"tone\": \"\"}";
        data.as_object()?.iter().find_map(|(name, rows)| {
            let Some(rows) = rows.as_array() else {
                return Some(format!("\"data.{name}\": a table is a list of rows; {ROW}"));
            };
            let bad = |r: &Value| serde_json::from_value::<Row>(r.clone()).is_err();
            let i = rows.iter().position(bad)?;
            Some(format!("\"data.{name}[{i}]\": {ROW}"))
        })
    }
    fn beat(beats: &Value) -> Option<String> {
        let bad = |v: &Value| serde_json::from_value::<Num>(v.clone()).is_err();
        let name = beats.as_object()?.iter().find(|(_, v)| bad(v))?.0;
        Some(format!("\"beats.{name}\": {}", plain("untagged enum")))
    }
    first(&all["parts"])
        .or_else(|| beat(&all["beats"]))
        .or_else(|| row(&all["data"]))
        .unwrap_or(e.to_string())
}
