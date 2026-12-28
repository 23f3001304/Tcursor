# src-tauri/src/ai/director/draft/refs.rs

The objects of the recording that an edit names.

## each

```rust
fn each(v: &mut Value, see: &mut dyn FnMut(&mut String))
```

Goes to every place of an op that names an object: what a look is for, a picture in a drawing, a spotlight.

## renamed

```rust
pub fn renamed(op: &EditOp, to: impl Fn(&str) -> Option<String>) -> Option<EditOp>
```

The same op with other names for its objects, because the draft and the real edit may count them differently. None as soon as one of them has no name there.
