# src-tauri/src/edit/art/part/spot.rs

A point of a line.

## Spot

```rust
pub struct Spot(pub [Num; 3]);
```

x and y, and z when the line goes through space. Written as two numbers when z is 0, so that flat drawings look as before.

## Spot::flat

```rust
pub fn flat(&self) -> bool
```

Whether it lies on the sheet at every moment.
