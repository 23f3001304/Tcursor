# src-tauri/src/make/clean/pixels.rs

A picture to work on.

## Pixels

```rust
pub struct Pixels
```

Width, height and RGBA, the opacity not in the colours.

## Pixels::new

```rust
pub fn new(w: usize, h: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> Self
```

From a function of the place.

## Pixels::read

```rust
pub fn read(png: &[u8]) -> Option<Self>
```

From a PNG of any kind.

## Pixels::png

```rust
pub fn png(&self) -> Vec<u8>
```

As a PNG.

## Pixels::at

```rust
pub fn at(&self, x: usize, y: usize) -> [u8; 4]
```

One pixel.

## Pixels::part

```rust
pub fn part(&self, [x, y]: [usize; 2], [w, h]: [usize; 2]) -> Self
```

A part of it.

## Pixels::open

```rust
pub fn open(&self) -> bool
```

Whether anything can be seen through.

## Pixels::on

```rust
pub fn on(&self, ground: u8) -> Self
```

On a plain grey.

## Pixels::small

```rust
pub fn small(&self, side: usize) -> Self
```

Small enough for a square, with the right colours beside holes.

## Pixels::sized

```rust
pub fn sized(&self, [w, h]: [usize; 2]) -> Self
```

Stretched to a size, for a picture that came back a little larger or smaller than it was asked for.
