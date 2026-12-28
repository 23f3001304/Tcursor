# src-tauri/src/ai/director/ops/build/only.rs

The field `only` of every op that adds a look, and `object` of a spotlight.

## ONLY

```rust
pub static ONLY: &[Field] = &[ must("object", Kind::Id, "Its id, from find_object or list_objects. \"all\" in a change: everything again."), may("rest", Kind::Flag, "true turns it round: everything but the object. Words and graphics then stand behind it."), may("soft", Kind::Num(0.0, WIDE), "How soft the change at its edge is, in pixels of a picture 1080 high. 0 is sharp, 4 to 12 is usual."), may("grow", Kind::Num(-WIDE, WIDE), "So many pixels more all around, or fewer."), may("reach", Kind::Num(0.0, 600.0), "With rest: only this near to the object, as for a glow or grain around it."), ]
```

Its fields. The schema and the check are made from them.

## known

```rust
pub fn known(doc: &EditDoc, id: &str) -> Result<(), String>
```

Refuses an object that is not there and names those that are.

## told

```rust
fn told(a: &Args, doc: &EditDoc, dur_ms: u32) -> Result<Option<Option<Only>>, String>
```

Reads `only`. The outer `None` means that nothing was said, the inner one that the look is for everything again.

## lay

```rust
pub fn lay(ops: &mut [EditOp], a: &Args, doc: &EditDoc, dur_ms: u32) -> Result<(), String>
```

Lays it over the edits that make or change the look.

## lit

```rust
pub fn lit(a: &Args, doc: &EditDoc) -> Result<serde_json::Value, String>
```

The same for a spotlight, as the edit takes it.
