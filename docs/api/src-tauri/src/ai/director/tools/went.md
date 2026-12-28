# src-tauri/src/ai/director/tools/went.rs

What an op moved besides the block it was about: the scenes behind it.

## scenes

```rust
pub fn scenes(w: &Workspace) -> Vec<Block>
```

The scenes of the draft.

## went

```rust
pub fn went(was: &[Block], now: &[Block]) -> String
```

Names the scenes that an op moved and their new times. The model would otherwise put the next graphic where the scene was.
