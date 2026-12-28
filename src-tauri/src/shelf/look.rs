use super::image;
use super::roots::find;
use super::{Asset, Kind, ABOUT, CLEAR, DRAWING, FIRST, FRAMES, FULL, LIKE, PICTURE, THUMB};
use crate::edit::art::ready::photos::photo;
use crate::edit::art::Art;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Known {
    asset: Arc<Asset>,
    dir: PathBuf,
    drawing: Option<Arc<Art>>,
}

static KNOWN: Mutex<Option<HashMap<String, Known>>> = Mutex::new(None);

pub(super) fn read(dir: &Path) -> Option<Asset> {
    let bytes = std::fs::read(dir.join(ABOUT)).ok()?;
    let asset: Asset = serde_json::from_slice(&bytes).ok()?;
    let own = dir.file_name().and_then(|n| n.to_str());
    (own == Some(asset.id.as_str())).then_some(asset)
}

// A photograph that comes with TCursor. It has no folder.
fn bundled(id: &str) -> Option<Known> {
    let p = photo(id)?;
    let asset = Asset {
        id: id.to_string(),
        name: p.name.into(),
        kind: Kind::Picture,
        size: image::bundled(p)?.size.map(|v| v as f32),
        ..Asset::default()
    };
    Some(Known {
        asset: Arc::new(asset),
        dir: PathBuf::new(),
        drawing: None,
    })
}

fn known(id: &str) -> Option<Known> {
    let mut lock = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let all = lock.get_or_insert_default();
    if let Some(k) = all.get(id) {
        return Some(k.clone());
    }
    if let Some(k) = bundled(id) {
        all.insert(id.to_string(), k.clone());
        return Some(k);
    }
    let dir = find(id)?;
    let asset = Arc::new(read(&dir)?);
    let drawn = std::fs::read(dir.join(DRAWING)).ok();
    let drawing = drawn.and_then(|b| serde_json::from_slice(&b).ok());
    let k = Known {
        asset,
        dir,
        drawing: drawing.map(Arc::new),
    };
    all.insert(id.to_string(), k.clone());
    Some(k)
}

// What is kept under this id, from an open project or from the shelf.
pub fn asset(id: &str) -> Option<Arc<Asset>> {
    known(id).map(|k| k.asset)
}

pub fn drawing(id: &str) -> Option<Arc<Art>> {
    known(id).and_then(|k| k.drawing)
}

// A model on a floor, turning a little so that it is seen to be one.
fn on_stage(a: &Asset) -> Value {
    json!({
        "say": a.name,
        "size": [1600, 900],
        "parts": [{
            "id": "stage", "kind": "stage", "x": 0, "y": 0, "w": 1600, "h": 900,
            "eye": {"tip": 9}, "floor": {},
            "parts": [{
                "id": "model", "kind": "picture", "asset": a.id, "act": a.moves.first().cloned().unwrap_or_default(),
                "x": 300, "y": 130, "w": 1000, "h": 640,
                "flip": [[0, -38], [5, 26]], "come": {"how": "pop", "secs": 0.7}
            }]
        }]
    })
}

// A graphic to begin with: a drawing with all its parts, or a sheet with the picture on it.
pub fn begin(id: &str) -> Option<Value> {
    let k = known(id)?;
    if let Some(art) = k.drawing {
        return serde_json::to_value(&*art).ok();
    }
    if k.asset.kind == Kind::Model {
        return Some(on_stage(&k.asset));
    }
    Some(json!({
        "say": k.asset.name,
        "size": [1600, 900],
        "parts": [{
            "id": "picture", "kind": "picture", "asset": id,
            "x": 300, "y": 100, "w": 1000, "h": 700, "shade": 0.7,
            "come": {"how": "pop", "secs": 0.6}
        }]
    }))
}

// Everything a graphic names that is neither in an open project nor on the shelf.
pub fn missing(art: &Art) -> Vec<String> {
    let gone = art.assets().into_iter().filter(|id| known(id).is_none());
    gone.map(str::to_string).collect()
}

// The picture that was kept so that the same character can be made again.
pub fn first(id: &str) -> Option<Vec<u8>> {
    std::fs::read(dir(id)?.join(LIKE).join(FIRST)).ok()
}

// A file that shows it: the picture itself, the first frame of a film, or the small picture of a model.
pub fn shown(id: &str) -> Option<PathBuf> {
    let dir = dir(id)?;
    let frame = |end| dir.join(FRAMES).join(format!("0001.{end}"));
    let all = [
        dir.join(PICTURE),
        frame(CLEAR),
        frame(FULL),
        dir.join(THUMB),
    ];
    all.into_iter().find(|p| p.is_file())
}

pub(super) fn dir(id: &str) -> Option<PathBuf> {
    known(id).map(|k| k.dir)
}

// After something was added, renamed or taken away.
pub fn forget(id: &str) {
    let mut lock = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(all) = lock.as_mut() {
        all.remove(id);
    }
    super::solid::forget(id);
}
