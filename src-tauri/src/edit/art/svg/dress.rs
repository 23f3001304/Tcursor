use super::tones::{colour, length};
use super::Node;
use crate::edit::art::part::kinds::{Fill, Shades};
use std::collections::HashMap;

// How an element is drawn, with what it takes over from those around it.
#[derive(Clone, Debug)]
pub struct Dress {
    pub fill: String,
    pub fill_much: f32,
    pub line: String,
    pub line_much: f32,
    pub thick: f32,
    pub dash: Option<[f32; 2]>,
    pub odd: bool,
    pub hidden: bool,
    pub size: f32,
    pub weight: u16,
    pub family: String,
    pub anchor: String,
}

impl Default for Dress {
    fn default() -> Self {
        Dress {
            fill: "#000000".into(),
            fill_much: 1.0,
            line: "none".into(),
            line_much: 1.0,
            thick: 1.0,
            dash: None,
            odd: false,
            hidden: false,
            size: 16.0,
            weight: 400,
            family: String::new(),
            anchor: "start".into(),
        }
    }
}

// The rules of a <style> for single classes, ids and element names.
pub type Rules = HashMap<String, Vec<(String, String)>>;

fn pairs(css: &str) -> Vec<(String, String)> {
    let one = |p: &str| {
        let (k, v) = p.split_once(':')?;
        let v = v.trim().trim_end_matches("!important").trim();
        Some((k.trim().to_ascii_lowercase(), v.to_string()))
    };
    css.split(';').filter_map(one).collect()
}

pub fn rules(css: &str) -> Rules {
    let mut out = Rules::new();
    for block in css.split('}') {
        let Some((names, inside)) = block.split_once('{') else {
            continue;
        };
        for name in names.split(',') {
            let own = out.entry(name.trim().to_string()).or_default();
            own.extend(pairs(inside));
        }
    }
    out
}

const KEYS: [&str; 15] = [
    "fill",
    "fill-opacity",
    "fill-rule",
    "stroke",
    "stroke-opacity",
    "stroke-width",
    "stroke-dasharray",
    "opacity",
    "display",
    "visibility",
    "font-size",
    "font-weight",
    "font-family",
    "text-anchor",
    "transform",
];

// What is said about an element, the strongest last: its own attributes, the rules, its own style.
pub fn said(n: &Node, rules: &Rules) -> HashMap<String, String> {
    let own = KEYS
        .iter()
        .filter_map(|k| Some((k.to_string(), n.get(k)?.to_string())));
    let mut out: HashMap<String, String> = own.collect();
    let mut names = vec![n.name.clone()];
    names.extend(
        n.get("class")
            .unwrap_or_default()
            .split_whitespace()
            .map(|c| format!(".{c}")),
    );
    names.extend(n.get("id").map(|i| format!("#{i}")));
    for name in names {
        out.extend(rules.get(&name).into_iter().flatten().cloned());
    }
    out.extend(pairs(n.get("style").unwrap_or_default()));
    out
}

impl Dress {
    pub fn with(&self, said: &HashMap<String, String>) -> Dress {
        let mut d = self.clone();
        let much = |v: &str, or: f32| v.trim().parse::<f32>().unwrap_or(or).clamp(0.0, 1.0);
        for (key, v) in said.iter().filter(|(_, v)| *v != "inherit") {
            match key.as_str() {
                "fill" => d.fill = v.clone(),
                "fill-opacity" => d.fill_much = much(v, 1.0),
                "fill-rule" => d.odd = v == "evenodd",
                "stroke" => d.line = v.clone(),
                "stroke-opacity" => d.line_much = much(v, 1.0),
                "stroke-width" => d.thick = length(v).unwrap_or(d.thick),
                "stroke-dasharray" => {
                    let mut all = v.split([',', ' ']).filter_map(length);
                    let first = all.next().filter(|v| *v > 0.0);
                    d.dash = first.map(|a| [a, all.next().filter(|v| *v > 0.0).unwrap_or(a)]);
                }
                "display" => d.hidden |= v == "none",
                "visibility" => d.hidden = v == "hidden",
                "font-size" => d.size = length(v).unwrap_or(d.size),
                "font-weight" => {
                    d.weight = match v.as_str() {
                        "bold" | "bolder" => 700,
                        "normal" => 400,
                        v => v.parse().unwrap_or(d.weight),
                    }
                }
                "font-family" => d.family = v.to_ascii_lowercase(),
                "text-anchor" => d.anchor = v.clone(),
                _ => {}
            }
        }
        d
    }

    pub fn font(&self) -> &'static str {
        let has = |all: &[&str]| all.iter().any(|w| self.family.contains(w));
        match () {
            _ if has(&["mono", "courier", "consol"]) => "typewriter",
            _ if has(&["impact", "condensed", "anton"]) => "poster",
            _ if has(&["georgia", "times", "playfair"]) => "classic",
            _ if has(&["serif"]) && !has(&["sans"]) => "classic",
            _ => "",
        }
    }
}

fn written((tone, much): (String, f32)) -> String {
    match tone.is_empty() || much <= 0.0 {
        true => String::new(),
        false if much > 0.995 => tone,
        false => format!("{tone}/{:.2}", much),
    }
}

// The colours of a gradient: at most four of them, evenly picked, and which way they lead.
fn shades(n: &Node, all: &HashMap<&str, &Node>, rules: &Rules, much: f32) -> Option<Fill> {
    let far = |n: &Node| {
        n.get("href")
            .and_then(|h| h.strip_prefix('#'))
            .map(str::to_string)
    };
    let (mut own, mut hops) = (n, 0);
    while !own.nodes.iter().any(|s| s.name == "stop") && hops < 8 {
        own = all.get(far(own)?.as_str())?;
        hops += 1;
    }
    let stops: Vec<String> = own
        .nodes
        .iter()
        .filter(|s| s.name == "stop")
        .filter_map(|s| {
            let style = pairs(s.get("style").unwrap_or_default());
            let class = format!(".{}", s.get("class").unwrap_or_default());
            let ruled = rules.get(&class).into_iter().flatten().cloned();
            let of = |key: &str| {
                let mut all = ruled.clone().chain(style.iter().cloned());
                let found = all.find(|(k, _)| k == key).map(|(_, v)| v);
                found.or_else(|| s.get(key).map(str::to_string))
            };
            let (tone, a) = colour(&of("stop-color").unwrap_or("#000000".into()))?;
            let thin = of("stop-opacity")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            Some(written((tone.clone(), a * thin * much))).map(|w| {
                if w.is_empty() {
                    format!("{tone}/0")
                } else {
                    w
                }
            })
        })
        .collect();
    let last = stops.len().checked_sub(1)?;
    let n_of = stops.len().min(4);
    let pick = |i: usize| stops[(i * last) / n_of.saturating_sub(1).max(1)].clone();
    let along = |key: &str, or: f32| {
        let v = n.get(key).or(own.get(key));
        let part = |v: &str| match v.strip_suffix('%') {
            Some(p) => p.parse::<f32>().ok().map(|p| p / 100.0),
            None => v.parse().ok(),
        };
        v.and_then(part).unwrap_or(or)
    };
    let (dx, dy) = (
        along("x2", 1.0) - along("x1", 0.0),
        along("y2", 0.0) - along("y1", 0.0),
    );
    let turn = match n.name.as_str() {
        "radialGradient" => 90.0,
        _ => dy.atan2(dx).to_degrees(),
    };
    Some(Fill::Many(Shades {
        tones: (0..n_of).map(pick).collect(),
        turn,
        at: None,
    }))
}

pub fn filled(said: &str, much: f32, all: &HashMap<&str, &Node>, rules: &Rules) -> Option<Fill> {
    if let Some(id) = said.strip_prefix("url(") {
        let id = id.split(')').next()?.trim_matches(|c| "'\"# ".contains(c));
        return shades(all.get(id)?, all, rules, much);
    }
    let (tone, a) = colour(said)?;
    let w = written((tone, a * much));
    (!w.is_empty()).then_some(Fill::One(w))
}

pub fn lined(said: &str, much: f32, all: &HashMap<&str, &Node>, rules: &Rules) -> String {
    match filled(said, much, all, rules) {
        Some(Fill::One(c)) => c,
        Some(Fill::Many(s)) => s.tones.first().cloned().unwrap_or_default(),
        None => String::new(),
    }
}
