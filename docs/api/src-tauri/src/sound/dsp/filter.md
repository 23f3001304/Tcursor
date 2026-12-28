# src-tauri/src/sound/dsp/filter.rs

One filter with two states for all shapes. Its settings can change while it runs without a click.

## Shape

```rust
pub enum Shape {
    Low { hz: f32, q: f32 },
    High { hz: f32, q: f32 },
    Band { hz: f32, q: f32 },
    Bell { hz: f32, q: f32, db: f32 },
    LowShelf { hz: f32, db: f32 },
    HighShelf { hz: f32, db: f32 },
}
```

What it lets through.

## PLAIN

```rust
pub const PLAIN: f32 = 0.707;
```

The narrowness at which a filter has no peak.

## gain

```rust
pub fn gain(db: f32) -> f32
```

Decibels to a factor.

## db

```rust
pub fn db(gain: f32) -> f32
```

A factor to decibels.

## quiet

```rust
pub fn quiet(x: f32) -> f32
```

Turns numbers that nobody can hear into 0. Without it, silence after a sound costs twenty times the time.

## Filter

```rust
pub struct Filter {
    a: [f32; 3],
    m: [f32; 3],
    s: [f32; 2],
}
```

The filter and its two states.

## Filter::new

```rust
pub fn new(shape: Shape) -> Self
```

With this shape.

## Filter::low

```rust
pub fn low(hz: f32) -> Self
```

Lets pass what lies below.

## Filter::high

```rust
pub fn high(hz: f32) -> Self
```

Lets pass what lies above.

## Filter::band

```rust
pub fn band(hz: f32, q: f32) -> Self
```

Lets pass what lies around.

## Filter::turn

```rust
pub fn turn(&mut self, shape: Shape)
```

Another shape from now on.

## Filter::run

```rust
pub fn run(&mut self, x: f32) -> f32
```

One sample.

## Filter::all

```rust
pub fn all(mut self, x: &mut [f32])
```

A whole row of samples.

## through

```rust
pub fn through(two: &mut [Filter; 2], x: f32) -> f32
```

Two filters in a row, for a steeper edge.
