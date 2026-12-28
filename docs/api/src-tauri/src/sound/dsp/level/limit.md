# src-tauri/src/sound/dsp/level/limit.rs

A limiter that looks ahead and also sees peaks between the samples, which a player would otherwise cut off.

## between

```rust
fn between() -> [[f32; TAPS]; 3]
```

The weights for a quarter, a half and three quarters of the way between two samples.

## tops

```rust
fn tops(x: &[f32], near: f32, out: &mut [f32])
```

The height of the wave at and after each sample.

## true_peak

```rust
pub fn true_peak(x: &Stereo) -> f32
```

The highest point of a whole sound.

## limit

```rust
pub fn limit(x: &mut Stereo, most: f32)
```

Keeps a sound under a height. It turns down before a peak comes and back slowly after it. Nothing changes when nothing is too high.

## lowest_ahead

```rust
fn lowest_ahead(v: &mut [f32], ahead: usize)
```

Each value becomes the lowest of the next ones, which is what lets it turn down early.
