# src-tauri/src/edit/art/part/stage/own.rs

What single things in a stage do beyond their place: joints, cuts, coming apart, pins and streams.

## Joint

```rust
pub struct Joint {
    pub x: Option<Num>,
    pub y: Option<Num>,
    pub z: Option<Num>,
    pub turn: Option<Num>,
    pub tip: Option<Num>,
    pub flip: Option<Num>,
    pub scale: Option<Num>,
}
```

How one part of a model is moved out of its place, around its own middle. `scale` is 0 to 100.

## Joint::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of a joint, with its range.

## Cut

```rust
pub struct Cut {
    pub x: Option<Num>,
    pub y: Option<Num>,
    pub z: Option<Num>,
    pub turn: Option<Num>,
    pub tip: Option<Num>,
    pub fill: String,
}
```

What is taken away, counted from the middle of the part: all that lies to the right of `x`, over `y` and before `z`. Of several only the corner goes where all of them meet. `turn` and `tip` turn the cut in the part. `fill` is the colour of what it opens, otherwise each thing shows its own. It goes through all parts of a group. A part in a cut group with its own cut follows that one, and with `{}` it stays whole.

## Cut::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of a cut, with its range.

## Axis

```rust
pub enum Axis {
    X,
    Y,
    Z,
}
```

The way in which parts come apart. `y`, upwards, by default.

## Apart

```rust
pub struct Apart {
    pub much: Option<Num>,
    pub gap: Option<Num>,
    pub axis: Axis,
}
```

How far the parts of a group, a stage or a model are moved away from each other: `much` is 0 to 1, and at 1 there are `gap` units between them. Their middle stays where it is.

## Apart::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of it, with its range.

## Pin

```rust
pub struct Pin {
    pub to: String,
    pub x: Option<Num>,
    pub y: Option<Num>,
    pub z: Option<Num>,
    pub line: String,
    pub thick: Option<Num>,
    pub plate: String,
}
```

The spot that a flat part holds on to: the middle of what has the id `to`, or `x`, `y`, `z` units from it. The part's own `x` and `y` count from there. A line of the colour `line` (`ink` by default), `thick` units wide (2.5), goes to the spot. With `plate` words lie on a ground of that colour which is as large as they are.

## Pin::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of a pin, with its range.

## Stream

```rust
pub struct Stream {
    pub secs: Option<Num>,
    pub loose: Option<Num>,
    pub wide: Option<Num>,
}
```

`secs` is how long one copy takes for the whole way (8), `loose` how unevenly they follow each other, 0 to 1, and `wide` how far beside the line they go.

## Stream::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Every `Num` of a stream, with its range.
