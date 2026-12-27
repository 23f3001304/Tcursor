# src-tauri/src/ai/director/ops/build/drawn.rs

The op `graphic`, and `change` of one.

## change_of

The change of the drawing that an op says: its `art`, with `like` put into it. `None` when it says neither.

## tried

```rust
fn tried(now: &Art, change: &Value) -> Result<Art, String>
```

INVARIANT: the edit drops a faulty change without a word, so every change is tried here first and the reason is given back. Also refused: a drawing without parts, and an asset that does not exist.

## graphic

```rust
pub fn graphic(a: &Args) -> Ops
```

A new graphic. It needs `like` or `art`, and the result needs a `say`, its name on the timeline.

## change

```rust
pub fn change(a: &Args, id: &str, doc: &EditDoc) -> Result<EditOp, String>
```

New times, row or drawing for one that exists.
