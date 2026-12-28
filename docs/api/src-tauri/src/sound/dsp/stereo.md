# src-tauri/src/sound/dsp/stereo.rs

A sound with a left and a right side.

## Stereo

```rust
pub struct Stereo {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}
```

The samples of both sides, equally many.

## Stereo::silent

```rust
pub fn silent(n: usize) -> Self
```

So many samples of nothing.

## Stereo::secs

```rust
pub fn secs(s: f32) -> Self
```

So many seconds of nothing.

## Stereo::from_mono

```rust
pub fn from_mono(x: &[f32], pan: f32) -> Self
```

One row of samples at a place between left and right.

## Stereo::len

```rust
pub fn len(&self) -> usize
```

How many samples a side has.

## Stereo::is_empty

```rust
pub fn is_empty(&self) -> bool
```

Whether there are none.

## Stereo::add

```rust
pub fn add(&mut self, other: &Stereo, at: usize, gain: f32)
```

Adds another sound from a sample on.

## Stereo::add_sides

```rust
pub fn add_sides(&mut self, other: &Stereo, at: usize, gains: (f32, f32))
```

The same with a factor for each side.

## Stereo::add_mono

```rust
pub fn add_mono(&mut self, x: &[f32], at: usize, gain: f32, pan: f32)
```

Adds one row of samples at a place between left and right.

## Stereo::add_at

```rust
fn add_at(&mut self, l: &[f32], r: &[f32], at: usize, (a, b): (f32, f32))
```

What the three share. What lies outside is left out.

## Stereo::gain

```rust
pub fn gain(&mut self, by: f32)
```

Louder or softer.

## Stereo::each

```rust
pub fn each(&mut self, mut f: impl FnMut(f32) -> f32)
```

Changes every sample of both sides.

## Stereo::tint

```rust
pub fn tint(&mut self, shapes: &[Shape])
```

Runs filters over both sides, side by side on two threads.

## Stereo::peak

```rust
pub fn peak(&self) -> f32
```

The highest sample.

## Stereo::widen

```rust
pub fn widen(&mut self, hz: f32, below: f32, above: f32)
```

Makes everything above a pitch wider and keeps what lies below in the middle.

## sides

```rust
pub fn sides(pan: f32) -> (f32, f32)
```

The factors of both sides for a place from -1 to 1. Both together are equally loud everywhere.
