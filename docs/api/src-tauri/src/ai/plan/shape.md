# src-tauri/src/ai/plan/shape.rs

Which values each kind of edit takes. One table, read by `plan::offer` for both the schema and the prompt.

## Shape

```rust
pub struct Shape { pub kind: ProposalKind, pub needs: &'static [Field], pub may: &'static [Field], pub what: &'static str }
```

One kind of new edit: the values it must have, the ones it may have, and one line on what it does.

## SHAPES

The nine kinds that make something new. Zoom comes first, because models lean towards what they read first.

## changeable

```rust
pub fn changeable(kind: ItemKind) -> &'static [Field]
```

Which values of an item that is already there can be changed. Empty for a trim, which can only be removed or set again. Also what `ops::alter::change` checks an answer against.
