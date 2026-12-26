# src-tauri/src/edit/ops/batch.rs

Several edits sent as one (`EditOp::Batch`), so moving, deleting or duplicating many items is one step to undo.

## flatten

```rust
pub fn flatten(op: EditOp) -> Vec<EditOp>
```

The plain ops inside `op`, in the order they apply. An op that is not a batch comes back alone; a batch inside a batch gives up its ops where it stood. It walks a stack instead of calling itself, so the depth of the nesting can never overflow the call stack. Serde has its own limit (128 levels) on what can arrive over IPC, so this only matters for a batch built in Rust.

*Why flatten instead of applying recursively:* `edit::commands::apply_and_refit` has to look at every single op (a smart-typing zoom is refitted after its `UpdateZoom`), and with a flat list the ops inside a batch get exactly the treatment they would get alone.

### Used by

- `src-tauri/src/edit/ops/api.rs` - `apply`.
- `src-tauri/src/edit/commands.rs` - `apply_and_refit`.

### Behaviors

- `a_batch_applies_its_ops_in_order_as_one_operation`, `an_empty_batch_changes_nothing`, `a_nested_batch_keeps_the_order_it_reads_in`, `a_very_deep_batch_does_not_run_out_of_stack`.
