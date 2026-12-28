# src-tauri/src/export/looks/ink/art/picture/laid.rs

Where a picture lies in the box of its part.

## Laid

```rust
pub struct Laid { pub all: Frame, pub seen: Frame, pub round: f32, pub cut: bool }
```

`all` is the box that the whole picture would take and `seen` the one in which it is seen. `cut` says that it ends at the edges of `seen`.

## Laid::edges

```rust
pub fn edges(&self) -> [f32; 4]
```

The four edges of `seen`.

## Laid::place

```rust
pub fn place(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4]
```

A box in shares of the picture as four edges on the sheet, cut to what is seen.

## placed

```rust
pub fn placed([w, h]: [f32; 2], [x, y, bw, bh]: Frame, over: bool) -> Frame
```

The box in the middle of the part's box that something of a given size takes, inside of it or over all of it.

## closer

```rust
fn closer(s: &See, l: &Live, [sw, sh]: [f32; 2], [x, y, w, h]: Frame) -> Frame
```

Lays a picture so that the wanted part of it lies whole in the box, as large as it can be there. No edge of the picture comes into the box unless `zoom` is under 1.

## laid

```rust
pub fn laid(p: &Part, l: &Live, size: [f32; 2], at: Frame, whole: bool) -> Laid
```

The place of a part's picture. `whole` is for pictures that have no outline of their own.

## Own

```rust
pub struct Own { pub size: [f32; 2], pub whole: bool, pub around: Option<[f32; 4]> }
```

How large a picture is by itself. `whole` is one that fills its size to the edges, `around` the part of it that a cut-out fills.

## beyond

```rust
fn beyond([x, y, w, h]: Frame, [ax, ay, aw, ah]: [f32; 4]) -> Frame
```

The box of a whole picture whose part `around` lies on the given box.
