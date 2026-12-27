# src-tauri/src/export/looks/ink/art/chart/bars/funnel.rs

## funnel

```rust
pub fn funnel(pen: &mut Pen, s: &Sheet)
```

One centred bar for each row, as wide as its value. A number stands inside its bar when it fits, else beside it. From the second step on, the share of the step before is written, such as `41% of them`.
