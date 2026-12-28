# src-tauri/src/shelf/add/made.rs

Puts something that TCursor made on the shelf, with how it was made and with the marks that say so.

## New

```rust
pub struct New<'a>
```

The file and what comes with it.

## marked

```rust
fn marked(file: &Path, by: &str) -> Result<(), String>
```

Marks a picture that lies there.

## write

```rust
fn write(file: &Path, bytes: &[u8]) -> Result<(), String>
```

Writes a file.

## made

```rust
pub fn made(root: &Path, new: New) -> Result<Asset, String>
```

The asset. A picture keeps its own bytes and gets a small copy; a GLB goes the way of any 3D file.
