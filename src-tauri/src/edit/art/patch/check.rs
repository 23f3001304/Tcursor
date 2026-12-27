use crate::edit::art::num::NAMES;
use crate::edit::art::part::kinds::{Fill, Kind};
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::{find, icon};
use crate::edit::art::ready::styles::{style, styles};
use crate::edit::art::row::Row;
use crate::edit::art::shape::read::read;
use crate::edit::art::{Art, MAX_ALL, MAX_DEEP, MAX_LISTS};
use crate::export::looks::core::formula::Formula;
use serde_json::Value;
use std::collections::HashSet;

const FONTS: [&str; 4] = ["rounded", "classic", "typewriter", "poster"];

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
            let name = p["id"]
                .as_str()
                .map_or(format!("parts[{i}]"), str::to_string);
            let keys = own.as_object()?.iter();
            let alone = |(k, v): &(&String, &Value)| {
                serde_json::from_value::<Part>(serde_json::json!({ k.as_str(): v })).is_err()
            };
            let key = keys.into_iter().find(alone).map(|(k, _)| k.as_str());
            return Some(match key {
                Some(key) => format!("\"{name}.{key}\": {e}"),
                None => format!("\"{name}\": {e}"),
            });
        }
        None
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
    first(&all["parts"])
        .or_else(|| row(&all["data"]))
        .unwrap_or(e.to_string())
}

fn deep(parts: &[Part]) -> usize {
    parts.iter().map(|p| 1 + deep(&p.parts)).max().unwrap_or(0)
}

fn no_icon(name: &str) -> String {
    let first = name.split('-').next().unwrap_or_default();
    let near = find(name, 8).into_iter().chain(find(first, 8));
    let near: Vec<&str> = near.take(8).collect();
    let more = match near.is_empty() {
        true => "Look for one with find_icons".into(),
        false => format!("Near it there are {}", near.join(", ")),
    };
    format!("there is no icon \"{name}\". {more}")
}

struct Sheet<'a> {
    art: &'a Art,
    ids: HashSet<&'a str>,
}

impl Sheet<'_> {
    fn colour(&self, said: &str) -> Result<(), String> {
        let own = said.split('/').next().unwrap_or(said);
        if said.is_empty() || own == "row" || self.art.tone(said).is_some() {
            return Ok(());
        }
        let mut all: Vec<&str> = self.art.tones.keys().map(String::as_str).collect();
        let dressed = style(&self.art.style).or(style("night"));
        all.extend(
            dressed
                .iter()
                .flat_map(|s| s.tones.keys().map(String::as_str)),
        );
        all.sort_unstable();
        all.dedup();
        Err(format!(
            "\"{said}\" is no colour. Write #rrggbb or one of {}",
            all.join(", ")
        ))
    }

    fn table(&self, name: &str) -> Result<(), String> {
        if self.art.data.contains_key(name) || (name.is_empty() && !self.art.data.is_empty()) {
            return Ok(());
        }
        let all: Vec<&str> = self.art.data.keys().map(String::as_str).collect();
        Err(match all.is_empty() {
            true => "it needs a table: \"data\": {\"name\": [[\"May\", 12]]}".into(),
            false => format!("there is no table \"{name}\". There are {}", all.join(", ")),
        })
    }

    fn id(&self, id: &str) -> Result<(), String> {
        match self.ids.contains(id) {
            true => Ok(()),
            false => Err(format!("there is no part \"{id}\"")),
        }
    }

    fn row(&self, r: &Row) -> Result<(), String> {
        self.colour(&r.tone)?;
        match r.icon.is_empty() || icon(&r.icon).is_some() {
            true => Ok(()),
            false => Err(no_icon(&r.icon)),
        }
    }

    fn part(&self, p: &Part) -> Result<(), String> {
        let at = |key: &str| {
            let name = format!("\"{}.{key}\"", p.id);
            move |e: String| format!("{name}: {e}")
        };
        for (key, n, ..) in p.clone().numbers() {
            n.check().map_err(at(key))?;
        }
        self.colour(&p.line).map_err(at("line"))?;
        match &p.fill {
            Some(Fill::One(c)) => self.colour(c).map_err(at("fill"))?,
            Some(Fill::Many(s)) => {
                if !(1..=4).contains(&s.tones.len()) {
                    return Err(at("fill")("it takes 1 to 4 \"tones\"".into()));
                }
                for c in &s.tones {
                    self.colour(c).map_err(at("fill"))?;
                }
            }
            None => {}
        }
        if !p.font.is_empty() && !FONTS.contains(&p.font.as_str()) {
            return Err(at("font")(format!("it is one of {}", FONTS.join(", "))));
        }
        for formula in formulas(&p.text) {
            Formula::read(formula, NAMES).map_err(at("text"))?;
        }
        if let Some(m) = p.many.as_ref().filter(|m| !m.data.is_empty()) {
            self.table(&m.data).map_err(at("many"))?;
        }
        if !p.along.is_empty() {
            self.id(&p.along).map_err(at("along"))?;
        }
        if !p.into.is_empty() {
            read(&p.into).map_err(at("into"))?;
        }
        match p.kind {
            Kind::Path => drop(read(&p.d).map_err(at("d"))?),
            Kind::Line if p.points.len() < 2 => {
                return Err(at("points")("a line needs at least two points".into()));
            }
            Kind::Link => {
                self.id(&p.from).map_err(at("from"))?;
                self.id(&p.to).map_err(at("to"))?;
            }
            Kind::Icon if p.icon != "row" && icon(&p.icon).is_none() => {
                return Err(at("icon")(no_icon(&p.icon)));
            }
            Kind::Picture if p.asset.is_empty() => {
                return Err(at("asset")("a picture needs the id of an asset".into()));
            }
            Kind::Chart => {
                let c = p.chart.as_ref();
                let c =
                    c.ok_or_else(|| at("chart")("it needs \"chart\": {\"kind\": ...}".into()))?;
                self.table(&c.data).map_err(at("chart"))?;
                let rows = self.art.table(&c.data);
                if let Some(f) = c.focus.iter().find(|f| !rows.iter().any(|r| r.name == **f)) {
                    return Err(at("chart")(format!("\"focus\": no row is called \"{f}\"")));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

// The formulas between the braces of a text. {name}, {note} and {a>b} are none.
fn formulas(text: &str) -> impl Iterator<Item = &str> {
    let inside = text.split('{').skip(1).filter_map(|p| p.split('}').next());
    inside
        .filter(|f| !matches!(*f, "name" | "note") && !f.contains('>'))
        .map(|f| f.rsplit_once(':').map_or(f, |(f, _)| f))
}

pub fn check(art: &Art) -> Result<(), String> {
    let all = art.all();
    if all.len() > MAX_ALL {
        return Err(format!(
            "it has {} parts, and {MAX_ALL} is the most",
            all.len()
        ));
    }
    if deep(&art.parts) > MAX_DEEP {
        return Err(format!(
            "groups lie more than {MAX_DEEP} deep in each other"
        ));
    }
    if art.data.len() > MAX_LISTS {
        return Err(format!("it has more than {MAX_LISTS} tables"));
    }
    if !art.style.is_empty() && style(&art.style).is_none() {
        let keys: Vec<&str> = styles().iter().map(|s| s.key.as_str()).collect();
        return Err(format!(
            "there is no style \"{}\". There are {}",
            art.style,
            keys.join(", ")
        ));
    }
    let mut ids = HashSet::new();
    if let Some(twice) = all.iter().find(|p| !ids.insert(p.id.as_str())) {
        return Err(format!("two parts are called \"{}\"", twice.id));
    }
    let sheet = Sheet { art, ids };
    for (name, tone) in &art.tones {
        if !tone.starts_with('#') || art.tone(name).is_none() {
            return Err(format!(
                "\"tones.{name}\": \"{tone}\" is no colour. Write #rrggbb"
            ));
        }
    }
    for (name, rows) in &art.data {
        for r in rows {
            let at = |e: String| format!("\"data.{name}\", row \"{}\": {e}", r.name);
            sheet.row(r).map_err(at)?;
        }
    }
    all.into_iter().try_for_each(|p| sheet.part(p))
}
