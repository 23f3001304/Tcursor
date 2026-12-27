mod dress;
mod holes;
mod tones;
mod walk;

use super::part::Part;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::collections::HashMap;

pub const MAX_BYTES: usize = 4 << 20;
const MAX_DEEP: usize = 60;
const MAX_NODES: usize = 6000;

// What an SVG draws, as parts that can be changed and moved one by one.
#[derive(Debug, Default)]
pub struct Drawn {
    pub size: [f32; 2],
    pub parts: Vec<Part>,
}

// An element with everything inside of it.
#[derive(Debug, Default)]
struct Node {
    name: String,
    set: HashMap<String, String>,
    text: String,
    nodes: Vec<Node>,
}

impl Node {
    fn get(&self, key: &str) -> Option<&str> {
        self.set.get(key).map(|v| v.trim())
    }

    fn number(&self, key: &str) -> Option<f32> {
        tones::length(self.get(key)?)
    }

    fn all<'a>(&'a self, out: &mut Vec<&'a Node>) {
        out.push(self);
        self.nodes.iter().for_each(|n| n.all(out));
    }
}

fn local(name: &[u8]) -> String {
    let name = String::from_utf8_lossy(name);
    name.rsplit(':').next().unwrap_or_default().to_string()
}

fn opened(e: &BytesStart) -> Node {
    let mut set = HashMap::new();
    for a in e.attributes().with_checks(false).flatten() {
        let v = String::from_utf8_lossy(&a.value).into_owned();
        let v = quick_xml::escape::unescape(&v).map_or(v.clone(), |v| v.into_owned());
        set.insert(local(a.key.as_ref()), v);
    }
    Node {
        name: local(e.name().as_ref()),
        set,
        ..Node::default()
    }
}

fn tree(text: &str) -> Result<Node, String> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().check_end_names = false;
    let mut open = vec![Node::default()];
    let mut count = 0;
    let close = |open: &mut Vec<Node>| {
        if open.len() > 1 {
            let done = open.pop().unwrap_or_default();
            if let Some(over) = open.last_mut() {
                over.nodes.push(done);
            }
        }
    };
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                open.push(opened(&e));
                count += 1;
            }
            Ok(Event::Empty(e)) => {
                open.push(opened(&e));
                close(&mut open);
                count += 1;
            }
            Ok(Event::End(_)) => close(&mut open),
            Ok(Event::Text(t)) => {
                if let Some(n) = open.last_mut() {
                    let raw = String::from_utf8_lossy(&t).into_owned();
                    n.text +=
                        &quick_xml::escape::unescape(&raw).map_or(raw.clone(), |v| v.into_owned());
                }
            }
            Ok(Event::CData(t)) => {
                if let Some(n) = open.last_mut() {
                    n.text += &String::from_utf8_lossy(&t);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => return Err(format!("it is no whole SVG: {e}")),
        }
        if open.len() > MAX_DEEP || count > MAX_NODES {
            return Err("it is too large to be taken apart".into());
        }
    }
    while open.len() > 1 {
        close(&mut open);
    }
    Ok(open.pop().unwrap_or_default())
}

pub fn read(text: &str) -> Result<Drawn, String> {
    if text.len() > MAX_BYTES {
        return Err("it is larger than 4 MB".into());
    }
    let root = tree(text)?;
    let svg = root.nodes.iter().find(|n| n.name == "svg");
    walk::drawn(svg.ok_or("it has no <svg>")?)
}

#[cfg(test)]
#[path = "svg_tests.rs"]
mod tests;
