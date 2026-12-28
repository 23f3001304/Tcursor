# src-tauri/src/ai/director/ops/build/gone.rs

Takes things out of the draft.

## one

```rust
pub fn one(id: &str, f: &Facts) -> Result<EditOp, String>
```

The edit that takes a block or an object away.

## remove

```rust
fn remove(b: &Block) -> Result<EditOp, String>
```

The op that takes a block away.

## all

```rust
pub fn all(what: &str, doc: &EditDoc) -> Ops
```

Removes every block of one kind. Refused when there are none.
