use super::super::place::{long, sub};
use super::*;
use serde_json::{json, Value};

// A small .glb file that is put together by hand.
pub struct Made {
    pub json: Value,
    pub data: Vec<u8>,
}

impl Made {
    // Four corners of a body one unit high that stands on its middle, with a part under another
    // one.
    pub fn new() -> Made {
        let mut m = Made {
            json: json!({
                "asset": {"version": "2.0"},
                "scenes": [{"nodes": [0]}],
                "nodes": [
                    {"name": "base", "children": [1], "translation": [1.0, 0.0, 0.0]},
                    {"name": "arm", "mesh": 0, "translation": [0.0, 2.0, 0.0]},
                ],
                "materials": [{"pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 0.0, 0.0, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.4,
                }}],
                "accessors": [], "bufferViews": [],
            }),
            data: vec![],
        };
        let points = m.add(
            "VEC3",
            &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        );
        let order = m.add("SCALAR", &[]);
        m.data.extend([0u8, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3]);
        m.json["accessors"][order]["count"] = 12.into();
        m.json["accessors"][order]["componentType"] = 5121.into();
        m.json["bufferViews"][order]["byteLength"] = 12.into();
        m.json["meshes"] = json!([{"primitives": [
            {"attributes": {"POSITION": points}, "indices": order, "material": 0},
        ]}]);
        m
    }

    pub fn add(&mut self, kind: &str, v: &[f32]) -> usize {
        let n = match kind {
            "SCALAR" => 1,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => 16,
        };
        let i = self.json["accessors"].as_array().unwrap().len();
        let view = json!({"buffer": 0, "byteOffset": self.data.len(), "byteLength": v.len() * 4});
        self.json["bufferViews"].as_array_mut().unwrap().push(view);
        let own =
            json!({"bufferView": i, "componentType": 5126, "count": v.len() / n, "type": kind});
        self.json["accessors"].as_array_mut().unwrap().push(own);
        self.data.extend(v.iter().flat_map(|v| v.to_le_bytes()));
        i
    }

    pub fn clip(&mut self, path: &str, way: &str, times: &[f32], values: &[f32]) {
        let (input, kind) = (
            self.add("SCALAR", times),
            if path == "rotation" { "VEC4" } else { "VEC3" },
        );
        let output = self.add(kind, values);
        self.json["animations"] = json!([{
            "name": "go",
            "channels": [{"sampler": 0, "target": {"node": 1, "path": path}}],
            "samplers": [{"input": input, "output": output, "interpolation": way}],
        }]);
    }

    pub fn glb(&self) -> Vec<u8> {
        let mut json = self.json.clone();
        json["buffers"] = json!([{"byteLength": self.data.len()}]);
        let mut text = json.to_string().into_bytes();
        text.resize(text.len().div_ceil(4) * 4, b' ');
        let mut data = self.data.clone();
        data.resize(data.len().div_ceil(4) * 4, 0);
        let mut out = b"glTF\x02\0\0\0".to_vec();
        let w = |out: &mut Vec<u8>, v: usize| out.extend((v as u32).to_le_bytes());
        w(&mut out, 28 + text.len() + data.len());
        for (kind, part) in [(0x4E4F_534A, text), (0x004E_4942, data)] {
            w(&mut out, part.len());
            w(&mut out, kind);
            out.extend(part);
        }
        out
    }

    pub fn model(&self) -> Model {
        open(&self.glb(), "a.glb").unwrap()
    }
}

pub fn open(bytes: &[u8], name: &str) -> Result<Model, String> {
    read(bytes, name, &|_| None, &|_| None)
}

pub fn still(_: &str) -> Option<Place> {
    None
}

pub fn near(a: P3, b: P3) {
    assert!(long(sub(a, b)) < 1e-4, "{a:?} is not {b:?}");
}

pub fn small_png(tone: [u8; 4]) -> Vec<u8> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, 2, 2);
    e.set_color(png::ColorType::Rgba);
    e.write_header()
        .unwrap()
        .write_image_data(&tone.repeat(4))
        .unwrap();
    out
}

#[test]
fn a_file_gives_its_parts_with_names_and_places() {
    let m = Made::new().model();
    let names: Vec<_> = m.parts.iter().map(|p| (p.name.as_str(), p.on)).collect();
    assert_eq!(names, [("base", None), ("arm", Some(0))]);
    let t = &m.things(None, 0.0, &still)[0];
    near(t.place.put([0.0; 3]), [1.0, 2.0, 0.0]);
    near(t.skin.tone, [1.0, 0.0, 0.0]);
    assert_eq!((t.skin.rough, t.skin.metal), (0.4, 0.0));
    // The file has no normals. The body gets some and is known to have no hole.
    assert!(t.mesh.closed && t.mesh.sound() && t.mesh.points.len() == 12);
}

#[test]
fn a_fitted_model_is_in_the_middle_and_one_unit_high() {
    let m = Made::new().model();
    let f = m.fitted();
    near(f.put([1.5, 2.5, 0.5]), [0.0; 3]);
    near(f.put([1.5, 3.0, 0.5]), [0.0, 0.5, 0.0]);
    let mut wide = Made::new();
    wide.json["nodes"][1]["scale"] = json!([16.0, 1.0, 1.0]);
    let m = wide.model();
    let [lo, hi] = m.things(None, 0.0, &still)[0]
        .room()
        .map(|p| m.fitted().put(p));
    assert!((hi[0] - lo[0] - 1.6).abs() < 1e-4);
}

#[test]
fn a_picture_comes_from_inside_the_file_or_from_the_one_who_asks() {
    let mut m = Made::new();
    m.json["textures"] = json!([{"source": 0}]);
    m.json["images"] = json!([{"uri": "a%20b.png"}]);
    m.json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index": 0});
    let own = |more: More, decode: Decode| {
        let m = read(&m.glb(), "a.glb", more, decode).unwrap();
        m.things(None, 0.0, &still)[0].skin.picture.clone()
    };
    let near = |n: &str| (n == "a b.png").then(|| small_png([200, 100, 50, 255]));
    // The material's red lies over it.
    assert_eq!(own(&near, &|_| None).unwrap().data[..4], [200, 0, 0, 255]);
    let photo = |_: &str| Some(b"\xff\xd8\xff".to_vec());
    let made = |b: &[u8]| Picture::new([1, 1], vec![b[0], 9, 9, 255]);
    assert_eq!(own(&photo, &made).unwrap().data, [255, 0, 0, 255]);
    assert!(own(&|_| None, &|_| None).is_none());
}

#[test]
fn an_obj_file_brings_its_colours_and_pictures() {
    let text = "mtllib my looks.mtl\no lid\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n\
                usemtl red one\nf 1/1 2/2 3/3 4/4\no box\nf -4/-4 -3/-3 -2/-2\nf 1 2 99\nf 1 x\n";
    let looks = "newmtl red one\nKd 1 0.5 0\nPr 0.3\nd 0.5\nmap_Kd a photo.png\n";
    let more = |n: &str| match n {
        "my looks.mtl" => Some(looks.as_bytes().to_vec()),
        "a photo.png" => Some(small_png([1, 2, 3, 255])),
        _ => None,
    };
    let m = read(text.as_bytes(), "a.obj", &more, &|_| None).unwrap();
    assert_eq!(
        m.parts.iter().map(|p| &p.name).collect::<Vec<_>>(),
        ["lid", "box"]
    );
    let t = m.things(None, 0.0, &still);
    assert_eq!((t[0].mesh.faces.len(), t[1].mesh.faces.len()), (2, 1));
    assert_eq!(
        (t[0].skin.tone, t[0].skin.rough, t[0].skin.alpha),
        ([1.0, 0.5, 0.0], 0.3, 0.5)
    );
    assert_eq!(t[0].skin.picture.as_ref().unwrap().data[..3], [1, 2, 3]);
    assert!(!t[0].mesh.closed && t[0].mesh.normals.iter().all(|n| *n == [0.0, 0.0, 1.0]));
}
