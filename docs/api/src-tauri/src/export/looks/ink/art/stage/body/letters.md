# src-tauri/src/export/looks/ink/art/stage/body/letters.rs

## FINE

```rust
const FINE: f32 = 120.0;
```

The units of an em while its outline is made of straight pieces.

## words

```rust
pub fn words(p: &Part, l: &Live, mid: [f32; 2], k: f32, deep: f32, round: Option<f32>) -> Bodies
```

Words as letters with depth, placed as on a sheet. The deeper they are, the further apart they stand. They break at `w`, but they do not shrink to fit `h`. Stars around words are left out. INVARIANT: letters that hang together are one body.
