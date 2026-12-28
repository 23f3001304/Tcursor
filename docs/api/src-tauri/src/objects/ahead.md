# src-tauri/src/objects/ahead.rs

What an export does before its first picture: it finds the shapes that are missing, so that the video shows the same as the editor.

## ahead

```rust
pub fn ahead(b: &Bench, paths: &ProjectPaths, open: &[Object], stop: &AtomicBool, tell: &dyn Fn(f32)) -> Vec<String>
```

Finds the given objects one after the other on a thread of its own and tells how much is done, from 0 to 1. The answer has one sentence for each that was not found. `stop` ends it.

## for_export

```rust
pub fn for_export(paths: &ProjectPaths, stop: &AtomicBool, on_progress: &dyn Fn(u8)) -> (u8, Vec<String>)
```

The same for a project that is exported. When something has to be found, that is the first half of the progress; the answer says where the progress goes on, and what the user has to be told.
