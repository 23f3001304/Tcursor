# src-tauri/src/shelf/brought.rs

Copies what a project's graphics use into the project, so that the project does not depend on the user's shelf.

## copy

```rust
pub(super) fn copy(from: &Path, to: &Path) -> std::io::Result<()>
```

Copies an asset folder. `asset.json` is copied last, so a copy that stopped half way does not count as an asset and is made again.

## used

```rust
pub(super) fn used<'a>(arts: impl Iterator<Item = &'a Art>) -> BTreeSet<String>
```

Every asset these drawings use, and those that the drawings among them use.

## bring

```rust
pub fn bring<'a>(project: &Path, arts: impl Iterator<Item = &'a Art>)
```

Puts a copy of each into `<project>/assets`, unless it is there. It runs on every save of the edit. A copy that fails is logged and tried again next time.
