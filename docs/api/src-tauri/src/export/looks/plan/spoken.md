# src-tauri/src/export/looks/plan/spoken.rs

## spoken

```rust
pub fn spoken(captions: &[Caption], from: f32, len: f32) -> Vec<Spoken>
```

The words of the captions that overlap a block, timed in seconds from the block's start `from`. A caption without word times shares its time evenly among its words.
