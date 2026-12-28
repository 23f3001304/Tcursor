# src-tauri/src/export/looks/ink/art/stage/cast/apart.rs

Moves the parts of something away from each other.

## Cast::split

```rust
pub fn split(&mut self, a: &Apart, l: &Live, on: &Place, parts: &[Range<usize>])
```

Parts over each other get room between them, parts side by side go together, and the middle of all stays where it is. What was cut off still counts for their size.
