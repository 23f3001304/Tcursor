# src-tauri/src/export/looks/plan/numbers/own.rs

The numbers that come from one look, and those of several looks that share a pass.

## look

```rust
pub fn look(r: &mut [[f32; 4]; ROWS], t: &Told, n: &Units, map: &Mat, k: f32, inside: bool)
```

Writes what the story said: its numbers, clicks, box, colours, settings, stroke points and cards. A colour chosen by the user wins over the story's tint. Stroke points are padded to a fixed count.

## hits

```rust
fn hits(r: &mut [[f32; 4]; ROWS], t: &Told, all: &[Hit], map: &Mat, k: f32, inside: bool)
```

The clicks in pixels, or in window units for a shape. A look with a glass uses the first one for it.

## TOGETHER

```rust
pub const TOGETHER: usize = PTS / MEMBER;
```

So many looks fit in one shared pass.

## members

```rust
pub fn members(u: &mut U, all: &[U])
```

Writes the looks that share a pass where a drawn line has its points, six rows each, and their number. `Part` in `parts.wgsl` reads them. How much of each shows is measured against the one that shows the most, and the pass as a whole shows as much as that one, so a look alone gives the same picture as in a pass of its own.

## haze

```rust
pub fn haze(all: &[U]) -> [f32; 2]
```

The strongest blur and the strongest darkness that several looks with words ask for.

### Behaviours

`own_tests.rs`.
