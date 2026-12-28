use super::dress::{filled, lined, rules, said, Dress, Rules};
use super::holes::holes;
use super::tones::{box_of, moves, pairs};
use super::{Drawn, Node};
use crate::edit::art::num::Num;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::edit::art::shape::read::{oval, read};
use crate::edit::art::shape::{after, put, Matrix, Outline, SAME};
use crate::edit::art::{MAX_ALL, SIDES};
use crate::edit::words::ink::Side;
use std::collections::{HashMap, HashSet};

const MAX_USES: usize = 12;

struct Walk<'a> {
    all: HashMap<&'a str, &'a Node>,
    rules: Rules,
    ids: HashSet<String>,
    count: usize,
}

fn is(v: f32) -> Option<Num> {
    Some(Num::Is((v * 100.0).round() / 100.0))
}

// How much longer things get by it.
fn grows(m: &Matrix) -> f32 {
    (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
}

fn upright(m: &Matrix) -> bool {
    m[1].abs() < 1e-5 && m[2].abs() < 1e-5 && m[0] > 0.0 && m[3] > 0.0
}

impl<'a> Walk<'a> {
    fn id(&mut self, n: &Node) -> String {
        let own = n.get("id").or(n.get("label")).unwrap_or_default();
        let mut id: String = own.chars().take(60).collect();
        if id.is_empty() {
            return id;
        }
        let first = id.clone();
        let mut nth = 2;
        while !self.ids.insert(id.clone()) {
            id = format!("{first}-{nth}");
            nth += 1;
        }
        id
    }

    fn outline(n: &Node) -> Option<Outline> {
        let v = |key: &str| n.number(key).unwrap_or(0.0);
        match n.name.as_str() {
            "path" => read(n.get("d")?).ok(),
            "circle" => Some(oval([v("cx"), v("cy")], [v("r"); 2])),
            "ellipse" => Some(oval([v("cx"), v("cy")], [v("rx"), v("ry")])),
            "line" => read(&format!("M{} {}L{} {}", v("x1"), v("y1"), v("x2"), v("y2"))).ok(),
            "polyline" | "polygon" => {
                let all = pairs(n.get("points")?);
                let mut d = String::new();
                for (i, [x, y]) in all.iter().enumerate() {
                    d += &format!("{}{x} {y}", if i == 0 { "M" } else { "L" });
                }
                if n.name == "polygon" {
                    d.push('Z');
                }
                read(&d).ok()
            }
            "rect" => {
                let (x, y, w, h) = (v("x"), v("y"), v("width"), v("height"));
                let r = n.number("rx").or(n.number("ry")).unwrap_or(0.0);
                let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
                let (x1, y1) = (x + w, y + h);
                let d = format!(
                    "M{} {y}H{}A{r} {r} 0 0 1 {x1} {}V{}A{r} {r} 0 0 1 {} {y1}H{}A{r} {r} 0 0 1 {x} {}V{}A{r} {r} 0 0 1 {} {y}Z",
                    x + r, x1 - r, y + r, y1 - r, x1 - r, x + r, y1 - r, y + r, x + r
                );
                read(&d).ok()
            }
            _ => None,
        }
    }

    fn painted(&self, d: &Dress, m: &Matrix) -> Part {
        let line = lined(&d.line, d.line_much, &self.all, &self.rules);
        let k = grows(m);
        Part {
            fill: filled(&d.fill, d.fill_much, &self.all, &self.rules),
            thick: (!line.is_empty()).then(|| is(d.thick * k)).flatten(),
            dash: d
                .dash
                .filter(|_| !line.is_empty())
                .map(|v| v.map(|v| v * k)),
            line,
            ..Part::default()
        }
    }

    fn shape(&mut self, n: &Node, d: &Dress, m: &Matrix) -> Option<Part> {
        let mut p = self.painted(d, m);
        if p.fill.is_none() && p.line.is_empty() {
            return None;
        }
        let v = |key: &str| n.number(key).unwrap_or(0.0);
        let boxed = match n.name.as_str() {
            "rect" => Some((Kind::Box, [v("x"), v("y"), v("width"), v("height")])),
            "circle" => {
                let r = v("r");
                Some((Kind::Oval, [v("cx") - r, v("cy") - r, r * 2.0, r * 2.0]))
            }
            "ellipse" => {
                let (a, b) = (v("rx"), v("ry"));
                Some((Kind::Oval, [v("cx") - a, v("cy") - b, a * 2.0, b * 2.0]))
            }
            _ => None,
        };
        if let Some((kind, [x, y, w, h])) = boxed.filter(|_| upright(m)) {
            if w <= 0.0 || h <= 0.0 {
                return None;
            }
            let at = put(m, [x, y]);
            (p.kind, p.x, p.y) = (kind, is(at[0]), is(at[1]));
            (p.w, p.h) = (is(w * m[0]), is(h * m[3]));
            let r = n
                .number("rx")
                .or(n.number("ry"))
                .filter(|_| kind == Kind::Box);
            p.round = r.filter(|r| *r > 0.0).and_then(|r| is(r * m[0]));
            return Some(p);
        }
        let o = Self::outline(n)?.moved(m);
        p.kind = Kind::Path;
        // An open line has nothing to fill, but SVG fills it all the same.
        p.d = if d.odd { holes(o) } else { o }.write();
        Some(p)
    }

    fn words(&mut self, n: &Node, d: &Dress, m: &Matrix) -> Option<Part> {
        let text = said_in(n);
        if text.is_empty() {
            return None;
        }
        let spot = |key: &str| {
            let own = n.number(key);
            own.or_else(|| n.nodes.iter().find_map(|t| t.number(key)))
        };
        let at = put(m, [spot("x").unwrap_or(0.0), spot("y").unwrap_or(0.0)]);
        let size = d.size * grows(m);
        Some(Part {
            kind: Kind::Words,
            x: is(at[0]),
            // An SVG says where the letters stand, a part where their middle is.
            y: is(at[1] - size * 0.35),
            size: is(size),
            weight: is(d.weight.clamp(1, 1000) as f32),
            font: d.font().into(),
            side: Some(match d.anchor.as_str() {
                "middle" => Side::Middle,
                "end" => Side::Right,
                _ => Side::Left,
            }),
            text,
            fill: filled(&d.fill, d.fill_much, &self.all, &self.rules),
            ..Part::default()
        })
    }

    fn one(&mut self, n: &'a Node, over: &Dress, m: &Matrix, uses: usize) -> Option<Part> {
        if self.count >= MAX_ALL {
            return None;
        }
        let own = said(n, &self.rules);
        let d = over.with(&own);
        if d.hidden {
            return None;
        }
        let turned = own.get("transform").map_or(SAME, |t| moves(t));
        let m = after(m, &turned);
        let mut p = match n.name.as_str() {
            "g" | "a" | "svg" | "switch" | "symbol" => {
                let parts = self.many(&n.nodes, &d, &m, uses);
                match parts.is_empty() {
                    true => return None,
                    false => Part {
                        parts,
                        ..Part::default()
                    },
                }
            }
            "use" if uses < MAX_USES => {
                let of = *self.all.get(n.get("href")?.strip_prefix('#')?)?;
                let by = |key: &str| n.number(key).unwrap_or(0.0);
                let m = after(&m, &[1.0, 0.0, 0.0, 1.0, by("x"), by("y")]);
                let inner = self.one(of, &d, &m, uses + 1)?;
                Part {
                    parts: vec![inner],
                    ..Part::default()
                }
            }
            "text" => self.words(n, &d, &m)?,
            _ => self.shape(n, &d, &m)?,
        };
        let much = own
            .get("opacity")
            .and_then(|v| v.trim().parse::<f32>().ok());
        p.alpha = much.filter(|v| *v < 0.999).and_then(is);
        p.id = self.id(n);
        self.count += 1;
        // A group that says nothing of its own only makes the list of parts longer.
        let plain = p.id.is_empty() && p.alpha.is_none() && p.kind == Kind::Group;
        if plain && p.parts.len() == 1 {
            return p.parts.pop();
        }
        Some(p)
    }

    fn many(&mut self, nodes: &'a [Node], d: &Dress, m: &Matrix, uses: usize) -> Vec<Part> {
        let one = |n: &'a Node| self.one(n, d, m, uses);
        nodes.iter().filter_map(one).collect()
    }
}

fn said_in(n: &Node) -> String {
    let mut lines: Vec<String> = Vec::new();
    let own: Vec<&str> = n.text.split_whitespace().collect();
    if !own.is_empty() {
        lines.push(own.join(" "));
    }
    lines.extend(n.nodes.iter().map(said_in).filter(|t| !t.is_empty()));
    lines.join("\n")
}

pub fn drawn(svg: &Node) -> Result<Drawn, String> {
    let mut nodes = Vec::new();
    svg.all(&mut nodes);
    let css: String = nodes
        .iter()
        .filter(|n| n.name == "style")
        .map(|n| n.text.as_str())
        .collect();
    let mut w = Walk {
        all: nodes
            .iter()
            .filter_map(|n| Some((n.get("id")?, *n)))
            .collect(),
        rules: rules(&css),
        ids: HashSet::new(),
        count: 0,
    };
    let view = svg.get("viewBox").and_then(box_of);
    let [x, y, wide, high] = view.unwrap_or_else(|| {
        let side = |key: &str, or: f32| svg.number(key).filter(|v| *v > 0.0).unwrap_or(or);
        [0.0, 0.0, side("width", 300.0), side("height", 150.0)]
    });
    // Small drawings are made larger, so that their numbers stay easy to change, and huge ones as large as a sheet
    // can be.
    let side = wide.max(high);
    let k = (800.0 / side).max(1.0).min(SIDES.1 / side);
    let m = [k, 0.0, 0.0, k, -x * k, -y * k];
    let d = Dress::default().with(&said(svg, &w.rules));
    let parts = w.many(&svg.nodes, &d, &m, 0);
    if parts.is_empty() {
        return Err("it draws nothing that can be shown".into());
    }
    Ok(Drawn {
        size: [wide * k, high * k],
        parts,
    })
}
