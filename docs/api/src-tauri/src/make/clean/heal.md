# src-tauri/src/make/clean/heal.rs

Closes the hole that a thing leaves in a photograph. A painter returns the whole picture a little different everywhere, so only the place of the thing is taken from it, and its light is matched to what lies around.

## PAST

```rust
const PAST: usize = 110
```

How far past the edge of the thing the painted place is taken: the width divided by this.

## CELLS

```rust
const CELLS: usize = 64
```

The columns of the grid over which the difference of light is spread.

## ROUNDS

```rust
const ROUNDS: usize = 400
```

How often every cell of the hole takes the mean of its neighbours.

## SEEN

```rust
const SEEN: u8 = 6
```

From this opacity on something of the thing is there.

## passed

```rust
fn passed(
    of: &[f32],
    [w, h]: [usize; 2],
    r: usize,
    across: bool,
    f: impl Fn(&[f32]) -> f32,
) -> Vec<f32>
```

Runs `f` over the `r` values to both sides of every pixel, across or down.

## hole

```rust
fn hole(front: &Pixels) -> Vec<f32>
```

How much of the painted place is taken at every pixel, 0 to 1, with a soft edge.

## Drift

```rust
struct Drift {
    w: usize,
    h: usize,
    at: Vec<[f32; 3]>,
}
```

What the painter made lighter or darker, known around the hole and led smoothly across it.

## Drift::of

```rust
fn of(whole: &Pixels, painted: &Pixels, hole: &[f32]) -> Self
```

Measures it outside the hole and spreads it inside.

## Drift::read

```rust
fn read(&self, x: f32, y: f32) -> [f32; 3]
```

The difference at a place, `x` and `y` from 0 to 1.

## healed

```rust
pub fn healed(whole: &Pixels, front: &Pixels, painted: &Pixels) -> Pixels
```

The place without the thing. Outside the hole every pixel is the one of the photograph.
