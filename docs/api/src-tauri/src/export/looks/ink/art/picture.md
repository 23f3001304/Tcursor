# src-tauri/src/export/looks/ink/art/picture.rs

A `picture` part: something from the shelf. A picture keeps its proportions inside of the part's box, or fills the box and is cut when `clip` is set. A drawing from the shelf is drawn part by part, with its own time.

## DEEP

```rust
pub const DEEP: u8 = 4;
```

How many drawings may lie in each other. This ends a drawing that holds itself.

## placed

```rust
pub fn placed(size: [f32; 2], on: Frame, over: bool) -> Frame
```

The box in the middle of the part's box that something of a given size takes, inside of it or over all of it.

## inner

```rust
fn inner(pen: &mut Pen, art: &Art, l: &Live, on: Frame, t: f32)
```

A drawing inside of a drawing, at its second `t`. Its `come` plays. It does not leave by itself, it goes with its part. Its `behind`, `fit` and `hold` are not used.

## picture

```rust
pub fn picture(pen: &mut Pen, p: &Part, l: &Live, at: Frame, t: f32)
```

`t` is the seconds since the part came, which `play` overrides. `round` rounds the corners. `shade` draws a box shadow for a cut picture, else a shadow of the picture's own outline. An asset that is gone leaves its place empty.
