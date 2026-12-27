# src-tauri/src/export/looks/ink/words/loose/mod.rs

Words whose letters move one by one, or piece by piece where a script joins them.

## SIGNS

```rust
pub const SIGNS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
```

The signs that a letter runs through before it is found.

## sign

```rust
fn sign(i: usize, k: usize) -> char
```

One of them, always the same for the same two numbers.
