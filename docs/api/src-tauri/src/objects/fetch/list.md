# src-tauri/src/objects/fetch/list.rs

Which files the models are: address, size and hash of one fixed version each.

## File

```rust
pub struct File { pub url: &'static str, pub to: &'static str, pub bytes: u64, pub sha256: &'static str, pub holds: &'static str }
```

One file, or a zip that is unpacked into a folder.

## File::zip

```rust
pub fn zip(&self) -> bool
```

Whether it has to be unpacked.

## Pack

```rust
pub struct Pack { pub key: &'static str, pub files: &'static [File] }
```

Files that belong together.

## FINDING

```rust
pub static FINDING: Pack = Pack
```

Everything that finds objects: ONNX Runtime (MIT), SAM 2.1 small (Apache 2.0) and Longpipe (MIT).
