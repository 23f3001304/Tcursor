# src-tauri/src/sound/music/plan/shape.rs

Says what each bar does and how much goes on in it.

## usual

```rust
fn usual(part: Part) -> (f32, f32)
```

How full a part is by itself, at its beginning and at its end.

## bars

```rust
fn bars(clock: &Clock) -> Vec<Bar>
```

The bars of a clock.

## divided

```rust
fn divided(n: usize) -> Vec<(Part, usize)>
```

The parts of a piece that nobody has divided, by its length.

## by_itself

```rust
fn by_itself(all: &mut [Bar])
```

Gives the bars those parts. A change moves to a hit that lies near.

## as_told

```rust
fn as_told(all: &mut [Bar], told: &[(f32, Part)])
```

Gives them the parts that were asked for.

## curve

```rust
fn curve(energy: &[f32], k: f32) -> f32
```

The value of an energy curve at a place.

## shape

```rust
pub fn shape(clock: &Clock, secs: f32, told: &[(f32, Part)], energy: &[f32]) -> Way
```

The way of a piece, with its fills.
