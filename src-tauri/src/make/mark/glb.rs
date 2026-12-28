use super::{SOURCE, TOOL};
use serde_json::{json, Value};

const HEAD: usize = 12;
const JSON: &[u8] = b"JSON";

fn long(b: &[u8], at: usize) -> Option<usize> {
    let b: [u8; 4] = b.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(b) as usize)
}

// The same model with a note in it that a model made it. `None` when this is no GLB.
pub fn glb(bytes: &[u8], by: &str) -> Option<Vec<u8>> {
    if !bytes.starts_with(b"glTF") || bytes.get(HEAD + 4..HEAD + 8)? != JSON {
        return None;
    }
    let end = HEAD + 8 + long(bytes, HEAD)?;
    let mut all: Value = serde_json::from_slice(bytes.get(HEAD + 8..end)?).ok()?;
    let asset = all.as_object_mut()?.entry("asset").or_insert(json!({}));
    let extras = asset.as_object_mut()?.entry("extras").or_insert(json!({}));
    if !extras.is_object() {
        *extras = json!({ "was": extras });
    }
    extras["aiGenerated"] = true.into();
    extras["digitalSourceType"] = SOURCE.into();
    extras["madeBy"] = by.into();
    extras["madeWith"] = TOOL.into();
    let mut text = serde_json::to_vec(&all).ok()?;
    // INVARIANT: every block of a GLB is a multiple of four long, and this one is filled with spaces.
    text.resize(text.len().next_multiple_of(4), b' ');
    let rest = bytes.get(end..)?;
    let len = |n: usize| (n as u32).to_le_bytes();
    let whole = HEAD + 8 + text.len() + rest.len();
    Some(
        [
            &bytes[..8],
            &len(whole),
            &len(text.len()),
            JSON,
            &text,
            rest,
        ]
        .concat(),
    )
}
