mod gltf;
mod mend;
mod obj;
mod pose;

#[cfg(test)]
pub use mend::is_closed;

use super::place::{by, Place, P3};
use super::scene::{Mesh, Picture, Skin, Thing};
use pose::Track;
use std::sync::Arc;

// What a file may hold at most, over everything in it.
const BYTES: usize = 256 << 20;
const CORNERS: usize = 3_000_000;
const PARTS: usize = 8192;
const BODIES: usize = 4096;
const PIXELS: usize = 8192;
const PICTURES: usize = 256;
// How many pixels all pictures together may have.
const SPOTS: usize = 100_000_000;

// A part of a model with its own place, as its maker named it. Every part comes after the one it
// hangs on.
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub on: Option<usize>,
    rest: pose::Stand,
}

// A movement that comes with the file.
#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub secs: f32,
    tracks: Vec<Track>,
}

// Which parts pull at each corner of a body, and how much.
#[derive(Clone, Debug, Default)]
struct Pull {
    which: Vec<[u16; 4]>,
    share: Vec<[f32; 4]>,
}

// The parts that a body bends with, each with the place that takes a corner back to it.
type Joints = Arc<Vec<(usize, Place)>>;

#[derive(Clone, Debug)]
struct Body {
    part: usize,
    mesh: Arc<Mesh>,
    skin: Skin,
    bones: Option<(Joints, Arc<Pull>)>,
}

// A 3D file that was read: a character, a product or a scene.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub parts: Vec<Part>,
    pub clips: Vec<Clip>,
    bodies: Vec<Body>,
}

// Gives another file that lies next to the first one, by its name.
pub type More<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;
// Makes a picture of a file that is not a PNG.
pub type Decode<'a> = &'a dyn Fn(&[u8]) -> Option<Picture>;

// INVARIANT: the bytes come from anywhere. Whatever is in them, this gives a model that is safe to
// draw or one sentence that says what is wrong.
pub fn read(bytes: &[u8], name: &str, more: More, decode: Decode) -> Result<Model, String> {
    if bytes.len() > BYTES {
        return Err("This file is too large. 256 MB is the most.".into());
    }
    let end = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let start = bytes.iter().find(|b| !b.is_ascii_whitespace());
    let m = match end.as_str() {
        _ if bytes.starts_with(b"glTF") => gltf::read(bytes, more, decode),
        "gltf" | "glb" => gltf::read(bytes, more, decode),
        "obj" => obj::read(bytes, more, decode),
        _ if start == Some(&b'{') => gltf::read(bytes, more, decode),
        "fbx" | "blend" | "usdz" | "usd" | "stl" | "dae" | "3ds" => Err(format!(
            "A .{end} file cannot be read. Export it as .glb and add that one."
        )),
        _ => Err("This is not a 3D file that can be read. Use .glb, .gltf or .obj.".into()),
    }?;
    let corners: usize = m.bodies.iter().map(|b| b.mesh.points.len()).sum();
    match corners {
        0 => Err("There is nothing to see in this file.".into()),
        n if n > CORNERS => Err(large()),
        _ => Ok(m),
    }
}

fn large() -> String {
    "This model has too many corners. Make it simpler and export it again.".into()
}

// Another file next to the first one. Never one from somewhere else.
fn beside(name: &str, more: More) -> Option<Vec<u8>> {
    let plain = unescaped(name).replace('\\', "/");
    let plain = plain.trim_start_matches("./");
    let odd = |p: &str| p.is_empty() || p == ".." || p.contains(':') || p.contains('\0');
    if plain.len() > 400 || plain.split('/').any(odd) {
        return None;
    }
    more(plain).filter(|b| b.len() <= BYTES)
}

fn unescaped(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let hex = b
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok());
        match hex
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .filter(|_| b[i] == b'%')
        {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn named(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(80).collect()
}

impl Model {
    // The bodies as they stand at `t` seconds of a clip, or at rest. `moved` puts a part somewhere
    // else by its name: that move happens in the part's own axes around its own middle, and
    // everything that hangs on the part goes with it. Before the start and after the end of a clip
    // it stands still.
    pub fn things(
        &self,
        clip: Option<usize>,
        t: f32,
        moved: &dyn Fn(&str) -> Option<Place>,
    ) -> Vec<Thing> {
        let clip = clip.and_then(|c| self.clips.get(c));
        let places = pose::places(&self.parts, clip.map_or(&[], |c| &c.tracks), t, moved);
        let thing = |b: &Body| match &b.bones {
            Some((joints, pull)) => Thing {
                mesh: Arc::new(pose::bent(&b.mesh, joints, pull, &places)),
                skin: b.skin.clone(),
                ..Thing::default()
            },
            None => Thing {
                mesh: b.mesh.clone(),
                place: places[b.part],
                skin: b.skin.clone(),
                then: None,
            },
        };
        self.bodies.iter().map(thing).collect()
    }

    // The place that puts the model in the middle and makes it one unit high. A wide one gets
    // smaller, so that it is never wider or deeper than 1.6.
    pub fn fitted(&self) -> Place {
        let start = [[f32::MAX; 3], [f32::MIN; 3]];
        let [lo, hi] = self
            .things(None, 0.0, &|_| None)
            .iter()
            .fold(start, |[lo, hi], t| {
                let [a, b] = t.room();
                [
                    [0, 1, 2].map(|i| lo[i].min(a[i])),
                    [0, 1, 2].map(|i| hi[i].max(b[i])),
                ]
            });
        let size: P3 = [0, 1, 2].map(|i| hi[i] - lo[i]);
        let most = size[1].max(size[0] / 1.6).max(size[2] / 1.6);
        if !(most.is_finite() && most > 0.0) {
            return Place::STILL;
        }
        let k = 1.0 / most;
        let mid = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
        Place::at(by(mid, -k)).after(&Place::sized([k; 3]))
    }
}

// Reads the pictures of one file and counts what they take together.
struct Pictures<'a> {
    decode: Decode<'a>,
    tries: usize,
    left: usize,
}

impl<'a> Pictures<'a> {
    fn new(decode: Decode<'a>) -> Self {
        Pictures {
            decode,
            tries: PICTURES,
            left: SPOTS,
        }
    }

    // PNG is read here, everything else by the one who asks. Nothing for a picture that is broken
    // or too much.
    fn read(&mut self, bytes: &[u8]) -> Option<Arc<Picture>> {
        self.tries = self.tries.checked_sub(1)?;
        let p = match bytes.starts_with(b"\x89PNG") {
            true => png(bytes, self.left)?,
            false if self.left > 0 => (self.decode)(bytes)?,
            false => return None,
        };
        let ok = p.size.iter().all(|v| (1..=PIXELS as u32).contains(v));
        (ok && self.keeps(&p)).then(|| Arc::new(p))
    }

    // Whether there is still room for one more picture of this size.
    fn keeps(&mut self, p: &Picture) -> bool {
        let left = self.left.checked_sub(p.data.len() / 4);
        self.left = left.unwrap_or(self.left);
        left.is_some()
    }
}

fn png(bytes: &[u8], most: usize) -> Option<Picture> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?;
    let (w, h) = r.info().size();
    if w as usize > PIXELS || h as usize > PIXELS || w as usize * h as usize > most {
        return None;
    }
    let mut raw = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut raw).ok()?;
    let n = info.color_type.samples();
    let mut data = Vec::with_capacity(w as usize * h as usize * 4);
    for p in raw.get(..info.buffer_size())?.chunks_exact(n) {
        data.extend(match *p {
            [g] => [g, g, g, 255],
            [g, a] => [g, g, g, a],
            [r, g, b] => [r, g, b, 255],
            [r, g, b, a] => [r, g, b, a],
            _ => return None,
        });
    }
    Picture::new([w, h], data)
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
