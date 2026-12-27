# src-tauri/src/export/looks/ink/free/own/air.rs

The shader code for how a text bends (`warp`) and what is in the air around it (`air`).

## PLACE

```rust
const PLACE: &str = "m.x, m.y, m.u, m.v, m.t, m.left, m.len, m.p, m.mx, m.my, m.cx, m.cy, m.click";
```

The arguments every warp and air formula gets.

## colour

```rust
fn colour(c: Rgb) -> String
```

A colour as WGSL.

## code

```rust
pub fn code(w: &Words) -> Option<String>
```

`own_warp`, `own_air` and the constants `OWN_FRONT`, `OWN_NEAR` and `OWN_LIGHT`. `much` is the cover of the air and `tone` picks a place in its colours (by default how near the letters are). Air without its own colours takes the text's. `None` when there is neither warp nor `much`.
