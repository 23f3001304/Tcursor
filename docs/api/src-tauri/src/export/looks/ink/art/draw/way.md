# src-tauri/src/export/looks/ink/art/draw/way.rs

Where a line goes: through points that can move, or where two formulas lead.

## STEPS

```rust
const STEPS: usize = 480;
```

At how many places the two formulas are worked out.

## FLAT

```rust
const FLAT: f32 = 0.06;
```

A point this near to the straight way past it is left out, in units.

## off

How far a point is from the straight line through two others.

## thinned

The same line with fewer points where it is nearly straight. No piece passes over more than 24 of them, so that it never takes long.

## way

```rust
pub fn way(p: &Part, l: &Live) -> Vec<P2>
```

The line in its own units, without `x` and `y`. Nothing when a formula makes no sense.
