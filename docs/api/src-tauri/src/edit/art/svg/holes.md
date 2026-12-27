# src-tauri/src/edit/art/svg/holes.rs

## holes

```rust
pub fn holes(o: Outline) -> Outline
```

Makes the `evenodd` rule of SVG hold for the pen. With `evenodd` a contour inside of another is a hole whichever way it goes, while the pen tells holes by their direction. So each contour is turned around where needed: an even depth goes one way, an odd depth the other. The depth is taken from the first point of each contour.
