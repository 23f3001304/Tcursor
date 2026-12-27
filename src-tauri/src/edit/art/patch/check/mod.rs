mod faulty;

use crate::edit::art::num::NAMES;
use crate::edit::art::part::kinds::{Fill, Kind};
use crate::edit::art::part::stage::Body;
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::{find, icon};
use crate::edit::art::ready::styles::{style, styles};
use crate::edit::art::row::Row;
use crate::edit::art::shape::read::read;
use crate::edit::art::{Art, MAX_ALL, MAX_DEEP, MAX_LISTS};
use crate::export::looks::core::formula::Formula;
use crate::shelf::asset;
use std::collections::HashSet;

pub use faulty::faulty;

const FONTS: [&str; 4] = ["rounded", "classic", "typewriter", "poster"];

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
            Kind::Picture => figure(p)?,
            Kind::Solid if p.solid.shape == Body::Turned && p.points.len() < 2 => {
                return Err(at("points")(
                    "a turned body needs at least two points: [how far out, how high]".into(),
                ));
            }
            Kind::Stage => {
                if let Some(flat) = p.parts.iter().find_map(paper) {
                    return Err(format!(
                        "\"{}\" cannot stand in a stage. Build it from boxes, solids and words, with many and data for a chart, or lay it on the sheet over the stage",
                        flat.id
                    ));
                }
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

// A part in a stage that is only there on paper.
fn paper(p: &Part) -> Option<&Part> {
    match p.kind {
        Kind::Chart | Kind::Link | Kind::Stage => Some(p),
        _ => p.parts.iter().find_map(paper),
    }
}

// Whether a model has the movement and the parts that are asked of it.
fn figure(p: &Part) -> Result<(), String> {
    let s = &p.solid;
    if s.act.is_empty() && s.joints.is_empty() {
        return Ok(());
    }
    let Some(a) = asset(&p.asset) else {
        return Ok(());
    };
    let has = |all: &[String], name: &str| {
        let name = name.to_lowercase();
        all.iter().any(|n| n.to_lowercase().contains(&name))
    };
    let none = |key: &str, name: &str, all: &[String]| {
        let all = match all.is_empty() {
            true => "It has none".to_string(),
            false => format!("There are {}", all.join(", ")),
        };
        Err(format!(
            "\"{}.{key}\": there is no \"{name}\" in it. {all}",
            p.id
        ))
    };
    if !s.act.is_empty() && !has(&a.moves, &s.act) {
        return none("act", &s.act, &a.moves);
    }
    let exact = |name: &str| a.parts.iter().any(|n| n.eq_ignore_ascii_case(name));
    match s.joints.keys().find(|k| !exact(k)) {
        Some(k) => none("joints", k, &a.parts),
        None => Ok(()),
    }
}

// The formulas between the braces of a text. {name}, {note} and {a>b} are none.
fn formulas(text: &str) -> impl Iterator<Item = &str> {
    let inside = text.split('{').skip(1).filter_map(|p| p.split('}').next());
    inside
        .map(str::trim)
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
