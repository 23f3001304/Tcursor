# src-tauri/src/objects/engine/thing/pick/shape.rs

What a mask of the model looks like.

## MASK

```rust
pub const MASK: usize = 256
```

How many fields a mask has at each side.

## Shape

```rust
pub struct Shape { pub on: Vec<bool>, pub area: usize, pub sides: [usize; 4], pub firm: f32 }
```

Its fields, how many there are, its sides, and how little its size depends on where exactly the edge is drawn.

## field

```rust
fn field([x, y]: [f32; 2]) -> usize
```

The field of a place from 0 to 1.

## pieces

```rust
fn pieces(on: &[bool]) -> (Vec<u32>, Vec<usize>)
```

Which piece every field belongs to, and how large each piece is.

## Shape::of

```rust
pub fn of(mask: &[f32], clicks: &[[f32; 2]]) -> Option<Shape>
```

The shape of a mask without its specks. Pieces somebody clicked on are never specks. None when nothing is there.

## Shape::has

```rust
pub fn has(&self, click: [f32; 2]) -> bool
```

Whether a click lies on it.

## Shape::without

```rust
pub fn without(&self, o: &Shape) -> usize
```

How many of its fields the other one does not have.

## Shape::same

```rust
pub fn same(&self, o: &Shape) -> f32
```

How far two are the same, from 0 to 1.

## Shape::boxed

```rust
pub fn boxed(&self, wide: f32) -> f32
```

How far it is a box, with round corners or not, from 0 to 1.
