# src-tauri/src/sound/music/plan/clock.rs

Finds a pace at which the moments of a film fall on the beat.

## Stretch

```rust
pub struct Stretch {
    pub at: f32,
    pub beats: f32,
    pub beat: f32,
}
```

The way between two moments: so many beats of the same length.

## Clock

```rust
pub struct Clock {
    pub bpm: f32,
    pub stretches: Vec<Stretch>,
    pub end: f32,
    pub loose: Vec<f32>,
}
```

The pace and all stretches.

## odd

```rust
fn odd(beats: f32) -> f32
```

What it costs when a stretch is not made of whole bars.

## fill

```rust
fn fill(secs: f32, bpm: f32) -> (f32, f32)
```

The best number of beats for a time, and its cost.

## ring_secs

```rust
pub fn ring_secs(secs: f32) -> f32
```

How long the last chord rings.

## Clock::fit

```rust
pub fn fit(secs: f32, moments: &[f32], (slow, wish, fast): (f32, f32, f32)) -> Clock
```

Tries every pace that the style allows and takes the one that bends least. A moment that lies too near to another one becomes a loose one.
