# src-tauri/src/objects/find/drawn/carry/way.rs

How a thing has moved.

## Move

```rust
pub struct Move(pub [f32; 6])
```

A place `x, y` goes to `a x + b y + c, d x + e y + f`: moved, turned, and grown.

## Move::shift

```rust
pub fn shift(x: f32, y: f32) -> Move
```

Only moved.

## Move::of

```rust
pub fn of(&self, (x, y): Spot) -> Spot
```

Where a place goes.

## Move::on

```rust
pub fn on(&self, (x, y): (i32, i32)) -> Move
```

The same and a little further.

## Move::back

```rust
pub fn back(&self) -> Option<Move>
```

The way back. None when everything would fall onto one line.

## Move::fitted

```rust
pub fn fitted(all: &[(Spot, Spot)]) -> Option<Move>
```

The one that fits best to where some places have gone. None when they lie in one line.
