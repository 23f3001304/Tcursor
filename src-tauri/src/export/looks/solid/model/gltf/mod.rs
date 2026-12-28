mod bytes;
mod looks;
mod shape;

use super::super::place::{Place, P3};
use super::pose::{Stand, Track, Values, Way};
use super::{large, named, Clip, Decode, Model, More, Part, PARTS};
use bytes::{list, whole, File};
use serde_json::Value;

const CLIPS: usize = 512;
const TRACKS: usize = 20_000;
const DRACO: &str = "This file is packed with Draco. Export it again without compression.";
const KNOWN: [&str; 10] = [
    "EXT_texture_webp",
    "KHR_mesh_quantization",
    "KHR_materials_unlit",
    "KHR_materials_clearcoat",
    "KHR_materials_transmission",
    "KHR_materials_emissive_strength",
    "KHR_materials_ior",
    "KHR_materials_specular",
    "KHR_materials_sheen",
    "KHR_materials_volume",
];

// What a file asks for and cannot be shown without.
fn needs(json: &Value) -> Result<(), String> {
    let all = list(&json["extensionsRequired"]);
    let odd = all
        .iter()
        .filter_map(Value::as_str)
        .find(|e| !KNOWN.contains(e));
    let Some(e) = odd else { return Ok(()) };
    Err(match e {
        "KHR_draco_mesh_compression" => DRACO.into(),
        "EXT_meshopt_compression" | "KHR_meshopt_compression" => {
            "This file is packed with meshopt. Export it again without compression.".into()
        }
        "KHR_texture_basisu" => {
            "The pictures in this file are KTX2. Export it again with PNG or JPEG.".into()
        }
        _ => format!("This file needs “{}”, which cannot be read yet.", named(e)),
    })
}

pub fn read(bytes: &[u8], more: More, decode: Decode) -> Result<Model, String> {
    let file = File::open(bytes, more)?;
    needs(&file.json)?;
    let (parts, from) = parts(&file.json)?;
    // Which part each node of the file has become.
    let mut of = vec![None; list(&file.json["nodes"]).len()];
    from.iter()
        .enumerate()
        .for_each(|(part, node)| of[*node] = Some(part));
    let skins = looks::skins(&file, more, decode);
    let bodies = shape::bodies(&file, &from, &of, &skins)?;
    let clips = clips(&file, &of)?;
    Ok(Model {
        parts,
        clips,
        bodies,
    })
}

fn three(v: &Value, or: P3) -> P3 {
    let a = list(v);
    let get = |i: usize| a.get(i).and_then(Value::as_f64).map(|v| v as f32);
    [0, 1, 2].map(|i| get(i).filter(|v| v.is_finite()).unwrap_or(or[i]))
}

fn stand(n: &Value) -> Stand {
    let m: Vec<f32> = list(&n["matrix"])
        .iter()
        .filter_map(|v| Some(v.as_f64()? as f32))
        .collect();
    let q: Vec<f32> = list(&n["rotation"])
        .iter()
        .filter_map(|v| Some(v.as_f64()? as f32))
        .collect();
    let fixed =
        (m.len() == 16).then(|| Place([0, 1, 2].map(|r| [0, 1, 2, 3].map(|c| m[c * 4 + r]))));
    Stand {
        at: three(&n["translation"], [0.0; 3]),
        turn: match q.as_slice() {
            [x, y, z, w] => [*x, *y, *z, *w],
            _ => [0.0, 0.0, 0.0, 1.0],
        },
        size: three(&n["scale"], [1.0; 3]),
        fixed: fixed.filter(Place::sound),
    }
}

// The parts, each after the one it hangs on, and the node that each came from.
fn parts(json: &Value) -> Result<(Vec<Part>, Vec<usize>), String> {
    let nodes = list(&json["nodes"]);
    if nodes.len() > PARTS {
        return Err(large());
    }
    let scene = whole(&json["scene"]).unwrap_or(0);
    let mut roots: Vec<usize> = list(&json["scenes"][scene]["nodes"])
        .iter()
        .filter_map(whole)
        .collect();
    if roots.is_empty() {
        let mut inner = vec![false; nodes.len()];
        for c in nodes
            .iter()
            .flat_map(|n| list(&n["children"]))
            .filter_map(whole)
        {
            if let Some(i) = inner.get_mut(c) {
                *i = true;
            }
        }
        roots = (0..nodes.len()).filter(|i| !inner[*i]).collect();
    }
    let (mut out, mut from) = (vec![], vec![]);
    let mut seen = vec![false; nodes.len()];
    let mut next: Vec<(usize, Option<usize>)> =
        roots.into_iter().rev().map(|r| (r, None)).collect();
    while let Some((i, on)) = next.pop() {
        // A node that was there before would hang on itself.
        let Some(n) = nodes
            .get(i)
            .filter(|_| !std::mem::replace(&mut seen[i], true))
        else {
            continue;
        };
        let name = n["name"].as_str().map(named).filter(|s| !s.is_empty());
        let part = out.len();
        out.push(Part {
            name: name.unwrap_or_else(|| format!("part {}", part + 1)),
            on,
            rest: stand(n),
        });
        from.push(i);
        let inner: Vec<usize> = list(&n["children"]).iter().filter_map(whole).collect();
        next.extend(inner.into_iter().rev().map(|c| (c, Some(part))));
    }
    Ok((out, from))
}

fn clips(file: &File, of: &[Option<usize>]) -> Result<Vec<Clip>, String> {
    let mut out = vec![];
    let mut count = 0;
    for (i, a) in list(&file.json["animations"])
        .iter()
        .take(CLIPS)
        .enumerate()
    {
        let channels = list(&a["channels"]);
        count += channels.len();
        if count > TRACKS {
            return Err(large());
        }
        let mut tracks = vec![];
        for c in channels {
            let to = &c["target"];
            let part = whole(&to["node"]).and_then(|n| *of.get(n)?);
            let s = whole(&c["sampler"]).map(|s| &a["samplers"][s]);
            if let (Some(part), Some(s), Some(path)) = (part, s, to["path"].as_str()) {
                tracks.extend(track(file, part, path, s)?);
            }
        }
        let secs = tracks
            .iter()
            .filter_map(|t| t.times.last())
            .fold(0.0f32, |m, t| m.max(*t));
        if !tracks.is_empty() {
            let name = a["name"].as_str().map(named).filter(|n| !n.is_empty());
            out.push(Clip {
                name: name.unwrap_or_else(|| format!("clip {}", i + 1)),
                secs,
                tracks,
            });
        }
    }
    Ok(out)
}

fn track(file: &File, part: usize, path: &str, s: &Value) -> Result<Option<Track>, String> {
    let (Some(input), Some(output)) = (whole(&s["input"]), whole(&s["output"])) else {
        return Ok(None);
    };
    let way = match s["interpolation"].as_str() {
        Some("STEP") => Way::Step,
        Some("CUBICSPLINE") => Way::Curve,
        _ => Way::Line,
    };
    let values = match path {
        "translation" => Values::At(file.numbers::<3>(output)?),
        "rotation" => Values::Turn(file.numbers::<4>(output)?),
        "scale" => Values::Size(file.numbers::<3>(output)?),
        _ => return Ok(None),
    };
    let times: Vec<f32> = file.numbers::<1>(input)?.iter().map(|t| t[0]).collect();
    let n = match &values {
        Values::At(v) | Values::Size(v) => v.len(),
        Values::Turn(v) => v.len(),
    };
    let each = if way == Way::Curve { 3 } else { 1 };
    let sound = n >= times.len() * each && times.windows(2).all(|w| w[0] <= w[1]);
    Ok(sound.then_some(Track {
        part,
        way,
        times,
        values,
    }))
}

#[cfg(test)]
#[path = "gltf_tests.rs"]
mod tests;
