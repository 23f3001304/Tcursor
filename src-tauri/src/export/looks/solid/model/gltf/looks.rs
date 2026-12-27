use super::super::super::light::tone::{encoded, linear};
use super::super::super::scene::{Picture, Skin};
use super::super::{Decode, More, Pictures};
use super::bytes::{fetched, list, whole, File};
use super::three;
use serde_json::Value;
use std::sync::Arc;

fn part(v: &Value, or: f32) -> f32 {
    let v = v.as_f64().map(|v| v as f32).filter(|v| v.is_finite());
    v.unwrap_or(or).clamp(0.0, 1.0)
}

// A picture and the middle of each of its colours.
type Known = (Arc<Picture>, [f32; 3]);

struct Shelf<'a> {
    file: &'a File,
    more: More<'a>,
    pictures: Pictures<'a>,
    done: Vec<Option<Option<Known>>>,
}

impl Shelf<'_> {
    // The picture that a material names. One that cannot be read is left out: the body keeps its
    // colour.
    fn find(&mut self, texture: &Value) -> Option<Known> {
        let t = &self.file.json["textures"][whole(&texture["index"])?];
        let webp = &t["extensions"]["EXT_texture_webp"]["source"];
        let i = whole(webp).or_else(|| whole(&t["source"]))?;
        if let Some(done) = self.done.get(i)? {
            return done.clone();
        }
        let image = &self.file.json["images"][i];
        let far = image["uri"].as_str().and_then(|u| fetched(u, self.more));
        let own = || {
            whole(&image["bufferView"])
                .and_then(|v| self.file.view(v))
                .map(<[u8]>::to_vec)
        };
        let p = far.or_else(own).and_then(|b| self.pictures.read(&b));
        let known = p.map(|p| {
            let m = middle(&p);
            (p, m)
        });
        self.done[i] = Some(known.clone());
        known
    }

    // Roughness, metal and light go over a whole body here, so of their pictures only the middle is
    // needed.
    fn middle(&mut self, texture: &Value) -> [f32; 3] {
        self.find(texture).map_or([1.0; 3], |k| k.1)
    }

    // The picture with a colour laid over it.
    fn tinted(&mut self, p: Arc<Picture>, tone: [f32; 3]) -> Arc<Picture> {
        if tone.iter().all(|v| *v > 0.99) || !self.pictures.keeps(&p) {
            return p;
        }
        let over = |t: f32, v: usize| (encoded(linear(v as f32 / 255.0) * t) * 255.0 + 0.5) as u8;
        let table: [[u8; 256]; 3] = tone.map(|t| std::array::from_fn(|v| over(t, v)));
        let one = |c: &[u8]| {
            [
                table[0][c[0] as usize],
                table[1][c[1] as usize],
                table[2][c[2] as usize],
                c[3],
            ]
        };
        let data = p.data.chunks_exact(4).flat_map(one).collect();
        Picture::new(p.size, data).map_or(p, Arc::new)
    }
}

fn middle(p: &Picture) -> [f32; 3] {
    let all = p
        .data
        .chunks_exact(4)
        .fold([0u64; 3], |s, c| [0, 1, 2].map(|i| s[i] + c[i] as u64));
    all.map(|v| v as f32 / (p.data.len() / 4) as f32 / 255.0)
}

pub fn skins(file: &File, more: More, decode: Decode) -> Vec<Skin> {
    let mut shelf = Shelf {
        file,
        more,
        pictures: Pictures::new(decode),
        done: vec![None; list(&file.json["images"]).len()],
    };
    let all = list(&file.json["materials"]).iter().take(4096);
    all.map(|m| skin(m, &mut shelf)).collect()
}

fn skin(m: &Value, shelf: &mut Shelf) -> Skin {
    let (base, more) = (&m["pbrMetallicRoughness"], &m["extensions"]);
    let light = three(&base["baseColorFactor"], [1.0; 3]).map(|v| v.clamp(0.0, 1.0));
    let [_, by_rough, by_metal] = shelf.middle(&base["metallicRoughnessTexture"]);
    let rough = part(&base["roughnessFactor"], 1.0) * by_rough;
    let metal = part(&base["metallicFactor"], 1.0) * by_metal;
    let see_through = m["alphaMode"]
        .as_str()
        .is_some_and(|a| a == "BLEND" || a == "MASK");
    let mut out = Skin {
        tone: light.map(encoded),
        rough,
        metal,
        coat: part(&more["KHR_materials_clearcoat"]["clearcoatFactor"], 0.0),
        ..Skin::default()
    };
    if m["alphaMode"].as_str() == Some("BLEND") {
        out.alpha = part(&base["baseColorFactor"][3], 1.0);
    }
    let glass = part(
        &more["KHR_materials_transmission"]["transmissionFactor"],
        0.0,
    );
    out.alpha *= 1.0 - glass * 0.75;
    if let Some((p, _)) = shelf.find(&base["baseColorTexture"]) {
        out.picture = Some(shelf.tinted(p, light));
        out.holes = see_through;
    }
    if more.get("KHR_materials_unlit").is_some() {
        out.glow = 1.0;
    }
    shines(m, shelf, &mut out);
    out
}

fn shines(m: &Value, shelf: &mut Shelf, out: &mut Skin) {
    let own = three(&m["emissiveFactor"], [0.0; 3]).map(|v| v.max(0.0));
    let strong = &m["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"];
    let strong = strong.as_f64().map_or(1.0, |v| v as f32).clamp(0.0, 8.0);
    let mut most = own[0].max(own[1]).max(own[2]);
    if most <= 0.0 {
        return;
    }
    let tone = own.map(|v| encoded(v / most));
    if m.get("emissiveTexture").is_some() {
        let all = shelf.middle(&m["emissiveTexture"]);
        most *= linear(all[0].max(all[1]).max(all[2]));
    }
    out.glow = out.glow.max(most.min(1.0) * strong);
    // A lamp has the colour of its light, not of its glass.
    if out.glow > 0.5 && out.picture.is_none() {
        out.tone = tone;
    }
}
