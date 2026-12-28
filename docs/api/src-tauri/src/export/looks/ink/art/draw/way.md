# src-tauri/src/export/looks/ink/art/draw/way.rs

Where a line goes: through points that can move, or where two formulas lead. A band has two edges, led by three or four formulas.

## STEPS

```rust
const STEPS: usize = 480;
```

At how many places the two formulas are worked out.

## BAND

```rust
const BAND: usize = 240;
```

The same for a band.

## ROUGH

```rust
const ROUGH: usize = 32;
```

The same when only the room it takes is asked for.

## FLAT

```rust
const FLAT: f32 = 0.06;
```

A point this near to the straight way past it is left out, in units.

## off

How far a point is from the straight line through two others.

## needed

```rust
fn needed<const N: usize>(all: &[[P2; N]]) -> Vec<usize>
```

The numbers of the points that are needed: fewer where all lines are nearly straight, so that points that lie across from each other stay together. No piece passes over more than 24 of them, so that it never takes long.

## thinned

```rust
fn thinned<const N: usize>(l: &Live, pairs: [[&String; 2]; N], steps: usize) -> Vec<[P2; N]>
```

Where pairs of formulas lead, with only the points that are needed. The middle of a moving frame says which ones, so that both of its pages have the same.

## led

```rust
fn led<const N: usize>(l: &Live, pairs: [[&String; 2]; N], steps: usize) -> Vec<[P2; N]>
```

Where pairs of formulas lead, step by step. Nothing when one of them makes no sense.

## band

```rust
pub fn band(p: &Part, l: &Live, rough: bool) -> Vec<[P2; 2]>
```

Both edges of a band, without `x` and `y`: what stands together lies across from each other.

## way

```rust
pub fn way(p: &Part, l: &Live) -> Vec<P2>
```

The line in its own units, without `x` and `y`. Nothing when a formula makes no sense.
