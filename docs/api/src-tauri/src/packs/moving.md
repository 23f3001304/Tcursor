# src-tauri/src/packs/moving.rs

Moves all models to another folder.

## CHUNK

```rust
const CHUNK: usize
```

How much is copied at once.

## all

```rust
fn all(folder: &Path) -> std::io::Result<Vec<(PathBuf, u64)>>
```

Every file below a folder and how long it is.

## copy

```rust
fn copy(from: &Path, to: &Path, had: &mut dyn FnMut(u64) -> bool) -> std::io::Result<()>
```

Copies one file and tells how it goes on, which can end it.

## gone

```rust
fn gone(folder: &Path, files: &[(PathBuf, u64)])
```

Takes away files and the folders they leave empty.

## shift

```rust
pub fn shift(from: &Path, to: &Path, keep: &dyn Fn() -> Result<(), String>, tell: &dyn Fn(f32), stop: &dyn Fn() -> bool) -> Result<(), String>
```

Everything goes from one folder to another. On the same disk that is a new name; else all of it is copied, `keep` writes down the new place, and only then do the old files go. A stop or an error before that loses nothing.
