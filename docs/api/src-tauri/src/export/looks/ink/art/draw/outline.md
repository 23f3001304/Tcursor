# src-tauri/src/export/looks/ink/art/draw/outline.rs

The lines a part is made of, in the units around it.

## LINK_ROOM

The room between a link and the boxes it joins.

## mixed

```rust
fn mixed(a: &[Vec<P2>], b: &[Vec<P2>], much: f32) -> Vec<Vec<P2>>
```

One outline on its way to another: each contour is cut into the same number of points, and the points move to their partners. A contour without a partner grows out of a point of the other outline.

## piece

```rust
pub fn piece([x, y, w, h]: Frame, part: f32, fine: f32) -> Vec<Vec<P2>>
```

A piece of a pie in this box, from the top on clockwise, pressed as flat as the box. With `part` at 1 it is the whole oval.

## squared

```rust
pub fn squared([x, y, w, h]: Frame, round: f32, fine: f32) -> Vec<Vec<P2>>
```

An oval on its way to or from a box. Its corners are as round as `round` says, up to half of its shorter side, where it is an oval again.

## outline

```rust
pub fn outline(p: &Part, l: &Live, places: &Places, fine: f32) -> Vec<Vec<P2>>
```

The lines of a path, line, oval, box or link. A path with `into` and `morph` is mixed with the second outline. With `w` or `h` a path is stretched to that size. `fine` is how far a straight piece may lie from its curve on the sheet, so a small drawing that is made large is cut into more of them. Other kinds give nothing.

## riding

```rust
pub fn riding(p: &Part, l: &Live, places: &Places) -> Option<P2>
```

Where a part that rides on the line of `along` is now. Only the first contour of that line is used.
