use super::super::place::{unit, P3};
use super::super::scene::{Mesh, Picture, Skin};
use super::mend::{is_closed, with_normals};
use super::pose::Stand;
use super::{beside, large, named, Body, Decode, Model, More, Part, Pictures, BODIES, CORNERS};
use std::collections::HashMap;
use std::sync::Arc;

// The corners of one body while it is read: numbers of a point, a picture place and a normal, 0 for
// none.
#[derive(Default)]
struct Piece {
    part: usize,
    skin: String,
    corners: Vec<[u32; 3]>,
}

fn numbers<const N: usize>(words: &[&str]) -> [f32; N] {
    std::array::from_fn(|i| {
        let v = words.get(i).and_then(|w| w.parse::<f32>().ok());
        v.filter(|v| v.is_finite()).unwrap_or(0.0)
    })
}

// A number in a face counts from 1, or from the end when it is below zero.
fn index(word: Option<&str>, n: usize) -> u32 {
    let v = word.and_then(|w| w.parse::<i64>().ok()).unwrap_or(0);
    let v = if v < 0 { n as i64 + v + 1 } else { v };
    if v >= 1 && v <= n as i64 {
        v as u32
    } else {
        0
    }
}

pub fn read(bytes: &[u8], more: More, decode: Decode) -> Result<Model, String> {
    let text = String::from_utf8_lossy(bytes);
    let (mut points, mut uv, mut normals): (Vec<P3>, Vec<[f32; 2]>, Vec<P3>) = Default::default();
    let (mut names, mut known): (Vec<String>, HashMap<String, usize>) = Default::default();
    let mut shelf = Shelf {
        more,
        pictures: Pictures::new(decode),
        done: HashMap::new(),
    };
    let mut skins: HashMap<String, Skin> = HashMap::new();
    let mut pieces: Vec<Piece> = vec![];
    let mut which: HashMap<(usize, String), usize> = HashMap::new();
    let mut now = (0usize, String::new());
    let mut own = None;
    let mut total = 0;
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().take(4096).collect();
        let Some((first, rest)) = words.split_first() else {
            continue;
        };
        let name = || named(line.trim_start()[first.len()..].trim());
        match *first {
            "v" => points.push(numbers(rest)),
            "vt" => uv.push(numbers(rest)),
            "vn" => normals.push(numbers(rest)),
            "o" | "g" if names.len() < BODIES => {
                let name = name();
                now.0 = *known.entry(name.clone()).or_insert(names.len());
                if now.0 == names.len() {
                    names.push(name);
                }
                own = None;
            }
            "usemtl" => {
                now.1 = name();
                own = None;
            }
            "mtllib" => {
                if let Some(b) = beside(&name(), more) {
                    looks(&String::from_utf8_lossy(&b), &mut shelf, &mut skins);
                }
            }
            "f" => {
                let corner = |w: &&str| {
                    let mut p = w.split('/');
                    [points.len(), uv.len(), normals.len()].map(|n| index(p.next(), n))
                };
                let all: Vec<[u32; 3]> = rest.iter().map(corner).filter(|c| c[0] > 0).collect();
                let i = *own.get_or_insert_with(|| {
                    let next = pieces.len();
                    let i = *which.entry(now.clone()).or_insert(next);
                    if i == next {
                        pieces.push(Piece {
                            part: now.0,
                            skin: now.1.clone(),
                            corners: vec![],
                        });
                    }
                    i
                });
                for k in 2..all.len() {
                    pieces[i].corners.extend([all[0], all[k - 1], all[k]]);
                    total += 3;
                }
            }
            _ => {}
        }
        if total > CORNERS * 2 || points.len() > CORNERS || pieces.len() > BODIES {
            return Err(large());
        }
    }
    if names.is_empty() {
        names.push("model".into());
    }
    let body = |p: Piece| Body {
        part: p.part.min(names.len() - 1),
        mesh: Arc::new(mesh(&p.corners, &points, &uv, &normals)),
        skin: skins.get(&p.skin).cloned().unwrap_or_default(),
        bones: None,
    };
    let bodies = pieces
        .into_iter()
        .filter(|p| !p.corners.is_empty())
        .map(body)
        .collect();
    let part = |name: &String| Part {
        name: name.clone(),
        on: None,
        rest: Stand::default(),
    };
    Ok(Model {
        parts: names.iter().map(part).collect(),
        clips: vec![],
        bodies,
    })
}

fn mesh(corners: &[[u32; 3]], points: &[P3], uv: &[[f32; 2]], normals: &[P3]) -> Mesh {
    let (mut m, mut made) = (Mesh::default(), HashMap::new());
    let (has_uv, has_normals) = (
        corners.iter().any(|c| c[1] > 0),
        corners.iter().all(|c| c[2] > 0),
    );
    let ids: Vec<u32> = corners
        .iter()
        .map(|c| {
            *made.entry(*c).or_insert_with(|| {
                m.points.push(points[c[0] as usize - 1]);
                if has_normals {
                    m.normals.push(unit(normals[c[2] as usize - 1]));
                }
                if has_uv {
                    let t = if c[1] > 0 {
                        uv[c[1] as usize - 1]
                    } else {
                        [0.0; 2]
                    };
                    m.uv.push([t[0], 1.0 - t[1]]);
                }
                m.points.len() as u32 - 1
            })
        })
        .collect();
    m.faces = ids.chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect();
    if !has_normals {
        m = with_normals(&m.points, &m.uv, &m.faces).0;
    }
    m.closed = is_closed(&m.points, &m.faces);
    m
}

struct Shelf<'a> {
    more: More<'a>,
    pictures: Pictures<'a>,
    done: HashMap<String, Option<Arc<Picture>>>,
}

impl Shelf<'_> {
    fn find(&mut self, name: &str) -> Option<Arc<Picture>> {
        if !self.done.contains_key(name) {
            let p = beside(name, self.more).and_then(|b| self.pictures.read(&b));
            self.done.insert(name.into(), p);
        }
        self.done[name].clone()
    }
}

// The materials of a .mtl file by their names. Its colours are the ones that a screen shows.
fn looks(text: &str, shelf: &mut Shelf, out: &mut HashMap<String, Skin>) {
    let mut now = String::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().take(64).collect();
        let Some((first, rest)) = words.split_first() else {
            continue;
        };
        let last = || rest.last().copied().unwrap_or("");
        if *first == "newmtl" && out.len() < BODIES {
            now = named(line.trim_start()[first.len()..].trim());
            out.insert(now.clone(), Skin::default());
        }
        let Some(s) = out.get_mut(&now) else { continue };
        let [v] = numbers::<1>(rest);
        match *first {
            "Kd" => s.tone = numbers::<3>(rest).map(|v| v.clamp(0.0, 1.0)),
            // How sharp the shine is, from 0 to 1000.
            "Ns" => s.rough = (2.0 / (v.max(0.0) + 2.0)).powf(0.25).clamp(0.05, 1.0),
            "Pr" => s.rough = v.clamp(0.0, 1.0),
            "Pm" => s.metal = v.clamp(0.0, 1.0),
            "Pc" => s.coat = v.clamp(0.0, 1.0),
            "d" => s.alpha = v.clamp(0.0, 1.0),
            "Tr" => s.alpha = 1.0 - v.clamp(0.0, 1.0),
            "Ke" => {
                let own: P3 = numbers(rest);
                let most = own[0].max(own[1]).max(own[2]);
                if most > 0.01 {
                    (s.glow, s.tone) = (most.min(8.0), own.map(|v| (v / most).clamp(0.0, 1.0)));
                }
            }
            // Words that start with a line say how the picture lies there. Without them the name
            // may have spaces.
            "map_Kd" if rest.first().is_some_and(|w| w.starts_with('-')) => {
                s.picture = shelf.find(last())
            }
            "map_Kd" => s.picture = shelf.find(line.trim_start()[first.len()..].trim()),
            _ => {}
        }
    }
}
