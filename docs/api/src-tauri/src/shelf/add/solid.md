# src-tauri/src/shelf/add/solid.rs

Puts a 3D file on the shelf.

## LARGE

The side of `picture.png`, the portrait.

## SMALL

The side of the thumbnail.

## MOST_NAMES

The most part names that are written down.

## solid

```rust
pub fn solid(dir: &Path, src: &Path, bytes: &[u8], a: &mut Asset) -> Result<(), String>
```

Copies the file into `model/` as `model.<ending>`, with every file it names, so the asset stays whole when the user moves their own files. It writes the names of its parts and movements, and its size as thousandths of its fitted width and height. INVARIANT: only names that the reader let through are copied, and none leads out of the folder.
