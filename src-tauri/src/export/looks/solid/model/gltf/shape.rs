use super::super::super::place::{unit, Place};
use super::super::super::scene::{Mesh, Skin};
use super::super::mend::{is_closed, with_normals};
use super::super::{large, Body, Joints, Pull, BODIES, CORNERS};
use super::bytes::{list, whole, File};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

type Made = (Arc<Mesh>, Skin, Option<Arc<Pull>>);

// A shape and how bones pull at it.
type Shape = (Mesh, Option<Arc<Pull>>);

pub fn bodies(
    file: &File,
    from: &[usize],
    of: &[Option<usize>],
    skins: &[Skin],
) -> Result<Vec<Body>, String> {
    let mut made: Vec<Option<Vec<Made>>> = vec![None; list(&file.json["meshes"]).len()];
    let mut known: HashMap<usize, Joints> = HashMap::new();
    let mut out = vec![];
    let mut corners = 0usize;
    for (part, node) in from.iter().enumerate() {
        let n = &file.json["nodes"][*node];
        let Some(mesh) = whole(&n["mesh"]).filter(|m| *m < made.len()) else {
            continue;
        };
        if made[mesh].is_none() {
            made[mesh] = Some(pieces(file, mesh, skins)?);
        }
        let own = whole(&n["skin"]);
        if let Some(s) = own.filter(|s| !known.contains_key(s)) {
            known.insert(s, Arc::new(joints(file, s, of)?));
        }
        let joints = own.and_then(|s| known.get(&s)).filter(|j| !j.is_empty());
        for (mesh, skin, pull) in made[mesh].iter().flatten() {
            corners += mesh.points.len();
            if out.len() >= BODIES || corners > CORNERS {
                return Err(large());
            }
            out.push(Body {
                part,
                mesh: mesh.clone(),
                skin: skin.clone(),
                bones: joints.cloned().zip(pull.clone()),
            });
        }
    }
    Ok(out)
}

fn joints(file: &File, skin: usize, of: &[Option<usize>]) -> Result<Vec<(usize, Place)>, String> {
    let s = &file.json["skins"][skin];
    let back = whole(&s["inverseBindMatrices"])
        .map(|i| file.numbers::<16>(i))
        .transpose()?;
    let place = |i: usize| match back.as_ref().and_then(|b| b.get(i)) {
        Some(m) => Place([0, 1, 2].map(|r| [0, 1, 2, 3].map(|c| m[c * 4 + r]))),
        None => Place::STILL,
    };
    let all = list(&s["joints"]).iter().take(4096).enumerate();
    // A joint that is not in the scene stays where it is, so that the others keep their numbers.
    Ok(all
        .map(|(i, j)| {
            (
                whole(j).and_then(|j| *of.get(j)?).unwrap_or(usize::MAX),
                place(i),
            )
        })
        .collect())
}

fn pieces(file: &File, mesh: usize, skins: &[Skin]) -> Result<Vec<Made>, String> {
    let mut out = vec![];
    for p in list(&file.json["meshes"][mesh]["primitives"])
        .iter()
        .take(BODIES)
    {
        if p["extensions"].get("KHR_draco_mesh_compression").is_some() {
            return Err(super::DRACO.into());
        }
        let skin = whole(&p["material"]).and_then(|m| skins.get(m)).cloned();
        if let Some((mesh, pull)) = piece(file, p)? {
            out.push((Arc::new(mesh), skin.unwrap_or_default(), pull));
        }
    }
    Ok(out)
}

fn piece(file: &File, p: &Value) -> Result<Option<Shape>, String> {
    let own = &p["attributes"];
    let Some(at) = whole(&own["POSITION"]) else {
        return Ok(None);
    };
    let points = file.numbers::<3>(at)?;
    if points.len() > CORNERS {
        return Err(large());
    }
    let order = match whole(&p["indices"]) {
        Some(i) => file.counts(i)?,
        None => (0..points.len() as u32).collect(),
    };
    let faces = faces(&order, whole(&p["mode"]).unwrap_or(4), points.len());
    if faces.is_empty() {
        return Ok(None);
    }
    let fits = |n: usize| n == points.len();
    let uv = whole(&own["TEXCOORD_0"])
        .map(|i| file.numbers::<2>(i))
        .transpose()?;
    let uv = uv.filter(|v| fits(v.len())).unwrap_or_default();
    let normals = whole(&own["NORMAL"])
        .map(|i| file.numbers::<3>(i))
        .transpose()?;
    let which = whole(&own["JOINTS_0"])
        .map(|i| file.numbers::<4>(i))
        .transpose()?;
    let share = whole(&own["WEIGHTS_0"])
        .map(|i| file.numbers::<4>(i))
        .transpose()?;
    let pull = which
        .zip(share)
        .filter(|(w, s)| fits(w.len()) && fits(s.len()));
    let mut pull = pull.map(|(w, s)| Pull {
        which: w.iter().map(|w| w.map(|v| v.max(0.0) as u16)).collect(),
        share: s.iter().map(|s| shared(*s)).collect(),
    });
    let mut mesh = match normals.filter(|n| fits(n.len())) {
        Some(n) => Mesh {
            points,
            normals: n.into_iter().map(unit).collect(),
            uv,
            faces,
            closed: false,
        },
        None => {
            let (mesh, from) = with_normals(&points, &uv, &faces);
            if let Some(p) = &mut pull {
                p.which = from.iter().map(|i| p.which[*i as usize]).collect();
                p.share = from.iter().map(|i| p.share[*i as usize]).collect();
            }
            mesh
        }
    };
    mesh.closed = is_closed(&mesh.points, &mesh.faces);
    Ok(Some((mesh, pull.map(Arc::new))))
}

// Shares that together are one.
fn shared(s: [f32; 4]) -> [f32; 4] {
    let s = s.map(|v| v.max(0.0));
    let all: f32 = s.iter().sum();
    match all > 1e-6 {
        true => s.map(|v| v / all),
        false => [1.0, 0.0, 0.0, 0.0],
    }
}

fn faces(order: &[u32], mode: usize, corners: usize) -> Vec<[u32; 3]> {
    let all: Vec<[u32; 3]> = match mode {
        4 => order.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        5 => order
            .windows(3)
            .enumerate()
            .map(|(i, c)| {
                if i % 2 == 0 {
                    [c[0], c[1], c[2]]
                } else {
                    [c[1], c[0], c[2]]
                }
            })
            .collect(),
        6 => order
            .windows(2)
            .skip(1)
            .map(|c| [order[0], c[0], c[1]])
            .collect(),
        _ => vec![],
    };
    let ok = |f: &[u32; 3]| f.iter().all(|i| (*i as usize) < corners);
    all.into_iter().filter(ok).collect()
}
