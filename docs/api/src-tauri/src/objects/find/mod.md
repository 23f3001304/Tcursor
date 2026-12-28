# src-tauri/src/objects/find/mod.rs

Finds the shape of an object in every picture of its time, once, and writes it down.

## find

```rust
pub fn find(paths: &ProjectPaths, o: &Object, w: &Watch, eyes: impl FnOnce(Ask) -> Result<Box<dyn Eyes>, String>) -> Result<PathBuf, String>
```

Finds an object and keeps its shape in the project. A box is followed without a model (`follow/boxed.md`), everything else with one (`drawn/mod.md`). `eyes` starts the model and is not called for a box. When it is stopped, nothing is left behind.
