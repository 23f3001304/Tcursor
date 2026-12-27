# src-tauri/src/export/looks/ink/free/act/at.rs

A pose as a flat array of numbers. The constants are the positions: distances in letter heights, angles in degrees, sizes as factors, colour as red, green, blue and how much of it. The first eight (`X` to `APART`) are the ones that `chance` changes. Formulas use these positions too, see `Play::formulas`.

## X

```rust
pub const X: usize = 0;
```

To the right.

## Y

```rust
pub const Y: usize = 1;
```

Down.

## Z

```rust
pub const Z: usize = 2;
```

Towards the viewer.

## TURN

```rust
pub const TURN: usize = 3;
```

Like a wheel.

## FLIP

```rust
pub const FLIP: usize = 4;
```

Over the top.

## SPIN

```rust
pub const SPIN: usize = 5;
```

Around the upright axis.

## SLANT

```rust
pub const SLANT: usize = 6;
```

Lean in degrees.

## APART

```rust
pub const APART: usize = 7;
```

Extra space between letters.

## SIZE

```rust
pub const SIZE: usize = 8;
```

Size factor.

## WIDE

```rust
pub const WIDE: usize = 9;
```

Width factor.

## TALL

```rust
pub const TALL: usize = 10;
```

Height factor.

## ALPHA

```rust
pub const ALPHA: usize = 11;
```

Opacity.

## BLUR

```rust
pub const BLUR: usize = 12;
```

Blur in letter heights.

## BOLD

```rust
pub const BOLD: usize = 13;
```

Thicker or thinner outline, -1 to 1.

## DUST

```rust
pub const DUST: usize = 14;
```

How far the letter is eaten away, 0 to 1.

## WRONG

```rust
pub const WRONG: usize = 15;
```

Chance of showing a wrong sign, 0 to 1.

## WEIGHT

```rust
pub const WEIGHT: usize = 16;
```

Added to the font weight.

## WIDTH

```rust
pub const WIDTH: usize = 17;
```

Added to the font width.

## ROOM

```rust
pub const ROOM: usize = 18;
```

How much of its place in the line it takes.

## SLOT

```rust
pub const SLOT: usize = 19;
```

Whether the letter is cut off outside its own place, so it can slide out of nothing.

## THERE

```rust
pub const THERE: usize = 20;
```

How far it is there at all. Plates use it to grow and shrink with the letters.

## PIVOT

```rust
pub const PIVOT: usize = 21;
```

The point it turns around, two numbers in halves of its own size.

## TONE

```rust
pub const TONE: usize = 23;
```

A colour of its own, four numbers.

## COUNT

```rust
const COUNT: usize = 27;
```

The length of a pose.

## FREE

```rust
const FREE: usize = 8;
```

How many of the first numbers chance changes.

## At

```rust
pub struct At(pub [f32; COUNT]);
```

One pose.

## REST

```rust
pub const REST: At = ..;
```

In place, full size, fully visible.

## pivot

```rust
pub fn pivot(a: Around) -> [f32; 2]
```

The hinge for `around`.

## hidden

```rust
fn hidden(p: &Pose) -> bool
```

Whether a pose cannot be seen: transparent, eaten, flat, in a slot and pushed out, or very far away.

## At::of

```rust
pub fn of(p: &Pose, around: Around, who: usize, nth: usize) -> At
```

A pose from the recipe. `who` and `nth` seed the chance, so each letter and each step differs but always the same way.

## At::mix

```rust
pub fn mix(&self, to: &At, p: f32) -> At
```

Between two poses. `p` may pass 1 for overshooting easings in distances, turns, sizes, weight and width; opacity and the like stop at 1. Sizes never go below 0.
