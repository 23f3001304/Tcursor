# src-tauri/src/export/looks/ink/art/chart/kit/steps.rs

The numbers of a scale.

## needed

The digits after the point that a number needs: 0 from 1000 on, else 0, 1 or 2.

## step

```rust
pub fn step(far: f32, about: f32) -> f32
```

A round step of a scale, 1, 2, 2.5, 5 or 10 times a power of ten, so that `far` has about `about` steps.

## RUNGS

```rust
const RUNGS: usize = 24;
```

The most lines a scale ever has.

## rungs

```rust
pub fn rungs(lo: f32, hi: f32, by: f32) -> impl Iterator<Item = f32>
```

The numbers of a scale: the multiples of `by` from `lo` to `hi`. *Why they are counted and not added up:* at a billion, adding a small step changes nothing, and a loop that waits for the end would never finish.

## above

```rust
pub fn above(lo: f32, hi: f32) -> f32
```

The upper end of a scale. It is always so far above the lower one that numbers of this size can lie between them.
