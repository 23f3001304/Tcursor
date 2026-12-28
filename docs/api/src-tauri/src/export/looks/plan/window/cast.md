# src-tauri/src/export/looks/plan/window/cast.rs

Which looks have a say about the window, and how much each of them.

## moves_for

```rust
pub fn moves_for(t: &Told) -> Option<Part>
```

For whom a look that moves the window is.

## Cast

```rust
pub struct Cast<'a> { pub shapes: Vec<&'a Told<'a>>, pub rest: Vec<&'a Told<'a>>, pub mid: P2, pub alpha: f32 }
```

The looks of a frame that move, light or draw on the window. `shapes` are those with a shape for it, `rest` all others.

## Cast::of

```rust
pub fn of(told: &'a [Told<'a>], mid: P2, alpha: f32) -> Cast<'a>
```

Sorts the looks of a frame.

## Cast::among

```rust
pub fn among(&self, keep: impl Fn(&Told) -> bool) -> Cast<'a>
```

The same with only some of them.

## Cast::gone

```rust
pub fn gone(&self, p: Part) -> f32
```

How far an object has left its place, from 0 to 1. Its shadow follows it.

## Cast::settled

```rust
pub fn settled(&self) -> Cast<'a>
```

Without the shapes that have not taken over yet.

## Cast::parts

```rust
pub fn parts(&self) -> Vec<Part>
```

For whom the looks are that move the window, each only once. None is everybody.

## Cast::takes

```rust
pub fn takes(&self) -> Vec<f32>
```

How far each shape has taken the window over.

## Cast::has

```rust
pub fn has(&self, t: &Told) -> bool
```

Whether a look is one of them.

## Cast::of_place

```rust
pub fn of_place(&self, place: Place) -> Vec<&'a Told<'a>>
```

Those of one place in the order of drawing.

## Cast::lights

```rust
pub fn lights(&self, behind: bool) -> Vec<&'a Told<'a>>
```

The looks that light the picture behind the window, or in front of it.

## Cast::with

```rust
pub fn with(&self, shapes: &[(&Told, f32)]) -> Shared
```

What they all say about the window together, when these shapes have so much of a say.

## Cast::shared

```rust
pub fn shared(&self) -> Shared
```

The same with every shape as far as it has taken over.

## weights

```rust
pub fn weights(takes: &[f32]) -> Vec<f32>
```

How much of the picture each of several shapes has: a later one covers those before it.
