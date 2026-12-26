# src-tauri/src/ai/plan/ops/space.rs

Free space on a row. Nothing the AI suggests may lie on top of something that is already there.

## free

```rust
pub fn free(from: u32, to: u32, taken: &[(u32, u32)]) -> Vec<(u32, u32)>
```

What is left of `from..to` once the taken spans are out of it, in time order. Also used by `context::moments` to take speech out of silence.

## longest

The longest piece that lasts at least `min`, the earlier one on a tie, or `None` when only scraps are left.

## taken

```rust
pub fn taken(items: &Items, kind: ItemKind, leave_out: &[&str]) -> Vec<(u32, u32)>
```

The spans of every item of a kind except the handles in `leave_out`: those the same answer removes, and the item that is itself being moved.

## shares_a_row

The kinds whose blocks may not overlap: zoom, layout, cut, speed. Texts and effects have rows of their own.

## drop_overlaps

```rust
pub fn drop_overlaps(sorted: Vec<AiProposal>) -> Vec<AiProposal>
```

Between the proposals themselves: within a kind, a later one overlapping one already kept is dropped. A zero-length item (a trim) still takes up its instant. Texts, blurs, highlights, removals and changes may share a moment, and only an exact repeat of one is dropped.
