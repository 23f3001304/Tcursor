# src-tauri/src/export/looks/ink/free/set/stand.rs

Places the letters of the broken lines.

## Set::stand

```rust
pub(super) fn stand(&mut self, t: Typed, f: Fit, y: &mut f32)
```

Adds the lines of one typed line from height `y` down, each starting at x = 0, and moves `y` on. Letters of different sizes share one baseline. Each takes as much of the line as it is wide.

## Set::align

```rust
pub(super) fn align(&mut self, side: Side)
```

Moves every line to its side, with the middle of the widest line at 0.
