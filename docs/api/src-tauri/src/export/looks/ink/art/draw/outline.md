# src-tauri/src/export/looks/ink/art/draw/outline.rs

The lines a part is made of, in the units around it.

## LINK_ROOM

The room between a link and the boxes it joins.

## mixed

```rust
fn mixed(a: &[Vec<P2>], b: &[Vec<P2>], much: f32) -> Vec<Vec<P2>>
```

One outline on its way to another: each contour is cut into the same number of points, and the points move to their partners. A contour without a partner grows out of a point of the other outline.

## outline

```rust
pub fn outline(p: &Part, l: &Live, places: &Places, fine: f32) -> Vec<Vec<P2>>
```

The lines of a path, line, oval, box or link. A path with `into` and `morph` is mixed with the second outline. With `w` or `h` a path is stretched to that size. Other kinds give nothing.

## riding

```rust
pub fn riding(p: &Part, l: &Live, places: &Places) -> Option<P2>
```

Where a part that rides on the line of `along` is now. Only the first contour of that line is used.
