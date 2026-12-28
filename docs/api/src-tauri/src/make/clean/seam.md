# src-tauri/src/make/clean/seam.rs

Makes a surface repeat without a seam: first the light, then the grain.

## BAND

```rust
const BAND: usize
```

The part of a side that overlaps.

## SEEN

```rust
const SEEN: f32
```

How much rougher than its surface a joint may be.

## CELLS

```rust
const CELLS: usize
```

How finely the light is looked at.

## ROUNDS

```rust
const ROUNDS: usize
```

How often it is spread.

## step

```rust
fn step(p: &Pixels, a: [usize; 2], b: [usize; 2]) -> f32
```

How different two pixels are.

## shows

```rust
pub(super) fn shows(p: &Pixels) -> bool
```

Whether a seam is seen when it repeats.

## wrapped

```rust
fn wrapped(p: &Pixels, band: usize) -> Pixels
```

Fades the right end over the left one.

## turned

```rust
fn turned(p: &Pixels) -> Pixels
```

Sides changed for top and bottom.

## even

```rust
fn even(p: &Pixels) -> Pixels
```

Takes away the difference of light between two opposite edges and spreads it over the whole surface.

## joined

```rust
pub fn joined(p: &Pixels) -> Pixels
```

The surface without a seam, a little smaller. One without a seam stays as it is.
