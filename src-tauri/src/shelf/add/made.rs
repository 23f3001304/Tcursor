use super::solid::{solid, Whole};
use super::{now_ms, number, put, slug, Asset, Kind};
use crate::make::{mark, Made};
use crate::shelf::{FIRST, LIKE, PICTURE, THUMB};
use std::path::Path;

// Something that was made here, and what comes with it.
pub struct New<'a> {
    pub name: String,
    pub made: Made,
    // The PNG or the GLB.
    pub bytes: &'a [u8],
    // Of a picture: its size and a small copy.
    pub size: [usize; 2],
    pub small: Vec<u8>,
    // The picture that the next one of the same character is made after, or that a model was made from.
    pub first: Option<Vec<u8>>,
}

fn marked(file: &Path, by: &str) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    write(file, &mark::png(&bytes, by).unwrap_or(bytes))
}

fn write(file: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(file, bytes).map_err(|e| e.to_string())
}

// Puts it on the shelf in `root`. INVARIANT: every file of it says that a model made it, also the small
// pictures.
pub fn made(root: &Path, new: New) -> Result<Asset, String> {
    let by = new.made.by.clone();
    let a = Asset {
        id: format!("{}-{:08x}", slug(&new.name), number(new.bytes)),
        name: new.name,
        added_ms: now_ms(),
        made: Some(new.made),
        ..Asset::default()
    };
    let glb = new.bytes.starts_with(b"glTF");
    let marked_bytes = match glb {
        true => mark::glb(new.bytes, &by),
        false => mark::png(new.bytes, &by),
    };
    let bytes = marked_bytes.ok_or("What came back cannot be read.")?;
    let src = Path::new("made.glb");
    let whole = glb.then(|| Whole::read(src, &bytes)).transpose()?;
    put(root, a, |dir, a| {
        match whole {
            Some(whole) => {
                solid(dir, src, &bytes, whole, a)?;
                marked(&dir.join(PICTURE), &by)?;
                marked(&dir.join(THUMB), &by)?;
            }
            None => {
                a.kind = Kind::Picture;
                a.size = new.size.map(|v| v as f32);
                write(&dir.join(PICTURE), &bytes)?;
                let small = mark::png(&new.small, &by).unwrap_or(new.small);
                write(&dir.join(THUMB), &small)?;
            }
        }
        match new.first {
            Some(png) => {
                std::fs::create_dir_all(dir.join(LIKE)).map_err(|e| e.to_string())?;
                write(
                    &dir.join(LIKE).join(FIRST),
                    &mark::png(&png, &by).unwrap_or(png),
                )
            }
            None => Ok(()),
        }
    })
}
