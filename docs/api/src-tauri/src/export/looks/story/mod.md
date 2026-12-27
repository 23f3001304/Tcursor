# src-tauri/src/export/looks/story/mod.rs

One place to find the gear of any look, across all story files and `ink`.

## made

The gear of the written effects (`made.md`).

## gear

```rust
pub fn gear(key: &str) -> Option<&'static Gear>
```

Every look of the catalogue has a gear and every gear has a look. A test holds this.
