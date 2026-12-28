mod faulty;
mod nest;
mod solid;

use crate::edit::art::braces::{bits, Bit};
use crate::edit::art::num::{ALONG, NAMES};
use crate::edit::art::part::kinds::{Fill, Kind};
use crate::edit::art::part::stage::Body;
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::{find, icon};
use crate::edit::art::ready::styles::{style, styles};
use crate::edit::art::row::Row;
use crate::edit::art::shape::read::read;
use crate::edit::art::{Art, MAX_DEEP, MAX_LISTS};
use crate::export::looks::core::formula::Formula;
use std::collections::HashSet;

pub use faulty::faulty;
use nest::nested;
use solid::{brought, figure, paper, space};

const FONTS: [&str; 6] = [
    "rounded",
    "classic",
    "typewriter",
    "poster",
    "italic",
    "hand",
];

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

fn font(name: &str) -> Result<(), String> {
    match name.is_empty() || FONTS.contains(&name) {
        true => Ok(()),
        false => Err(format!("it is one of {}", FONTS.join(", "))),
    }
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

    fn fill(&self, f: &Option<Fill>) -> Result<(), String> {
        match f {
            Some(Fill::One(c)) => self.colour(c),
            Some(Fill::Many(s)) if !(1..=4).contains(&s.tones.len()) => {
                Err("it takes 1 to 4 \"tones\"".into())
            }
            Some(Fill::Many(s)) => s.tones.iter().try_for_each(|c| self.colour(c)),
            None => Ok(()),
        }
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
        brought(&r.asset)?;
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
            let names: &[&str] = match key {
                "weight" | "stretch" | "slant" => ALONG,
                _ => NAMES,
            };
            n.check(names).map_err(at(key))?;
        }
        // What lies in anything else would never be seen.
        if !p.parts.is_empty() && !matches!(p.kind, Kind::Group | Kind::Stage) {
            let kind = format!("{:?}", p.kind).to_lowercase();
            return Err(format!(
                "\"{}\" is a {kind} and cannot hold parts. Only a group or a stage can",
                p.id
            ));
        }
        self.colour(&p.line).map_err(at("line"))?;
        self.fill(&p.fill).map_err(at("fill"))?;
        font(&p.font).map_err(at("font"))?;
        if let Some(s) = &p.letters.star {
            font(&s.font).map_err(at("star.font"))?;
            self.fill(&s.fill).map_err(at("star.fill"))?;
            self.colour(&s.mark).map_err(at("star.mark"))?;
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
        space(self, p)?;
        match p.kind {
            Kind::Path => drop(read(&p.d).map_err(at("d"))?),
            Kind::Line => match &p.curve {
                Some(both) => {
                    for f in both {
                        Formula::read(f, ALONG).map_err(at("curve"))?;
                    }
                }
                None if p.points.len() < 2 => {
                    return Err(at("points")(
                        "a line needs at least two points, or a curve".into(),
                    ));
                }
                None => {}
            },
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
            Kind::Graphic if p.art.is_none() => {
                return Err(at("art")(
                    "a graphic needs its drawing: \"art\": {\"like\": \"columns\", \"data\": {...}}".into(),
                ));
            }
            Kind::Solid if p.solid.shape == Body::Turned && p.points.len() < 2 => {
                return Err(at("points")(
                    "a turned body needs at least two points: [how far out, how high]".into(),
                ));
            }
            Kind::Stage => {
                if let Some(flat) = p.parts.iter().find_map(|q| paper(q, 0)) {
                    return Err(format!(
                        "\"{flat}\" cannot stand in a stage. Build it from boxes, solids and words, with many and data for a chart, or lay it on the sheet over the stage"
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

// The formulas between the braces of a text. {name}, {note} and {a>b} are none.
fn formulas(text: &str) -> impl Iterator<Item = &str> {
    let inside = bits(text).into_iter().filter_map(|b| match b {
        Bit::Inside(f) if !matches!(f, "name" | "note") && !f.contains('>') => Some(f),
        _ => None,
    });
    inside.map(|f| f.rsplit_once(':').map_or(f, |(f, _)| f))
}

pub fn check(art: &Art) -> Result<(), String> {
    nested(art)?;
    let all = art.all();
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
    for (i, s) in art
        .view
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.to.is_empty())
    {
        let at = |e| format!("\"view\", stop {}: {e}", i + 1);
        sheet.id(&s.to).map_err(at)?;
    }
    all.into_iter().try_for_each(|p| sheet.part(p))
}
