# src-tauri/src/ai/director/ops/build/scenes.rs

The op `scene`, and what has nothing to do in one.

## ms

```rust
fn ms(a: &Args) -> Option<u32>
```

`secs` in milliseconds.

## scene

```rust
pub fn scene(a: &Args) -> Ops
```

A new scene in front of `at`, or at the end.

## change

```rust
pub fn change(a: &Args, b: &Block) -> Result<EditOp, String>
```

Only the length can be changed. Its place in the film is changed with `move_clip`, and the refusal says so.

## recorded

```rust
pub(super) fn recorded(&self, (from, to): (u32, u32), what: &str) -> Result<(), String>
```

Refuses a span that lies on a scene, for ops that are about the recorded screen: zoom, layout and trim. `what` tells the model what to do instead.
