# src-tauri/src/ai/plan/ops/patch.rs

The one place in the AI that writes an update or a remove op. `add` and `alter` say which values change; the rest of a long update op is `None` here and nowhere else, so a new field on an `EditOp` is one line.

## Patch

```rust
pub struct Patch { start_ms, end_ms, scale, target, glide_ms, layout, radius, dim, strength, rect, factor, text, sub, pos, size }
```

Every value the AI can set on any kind of item, all optional. `glide_ms` is `(in, out)`. `sub` is doubly optional like the op's own: `Some(None)` takes the second line away.

## Patch::is_empty

Whether it changes nothing.

## Patch::op

```rust
pub fn op(self, kind: ItemKind, id: &str) -> Option<EditOp>
```

The update op for that kind of item: `UpdateZoom`, `UpdateLayoutSeg`, `UpdateEffect`, `UpdateText`, `UpdateCaption`, `UpdateCut` or `UpdateSpeed`. Values the kind does not have are ignored. `None` for a trim, which has no update op.

## remove

```rust
pub fn remove(kind: ItemKind, id: &str) -> EditOp
```

The op that takes an item out. For the trim that is `SetTrim { 0, 0 }`, the whole clip.
