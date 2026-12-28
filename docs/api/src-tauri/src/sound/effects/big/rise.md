# src-tauri/src/sound/effects/big/rise.rs

Sounds that lead to a moment and stop there.

## TOP

```rust
pub const TOP: f32 = 0.86;
```

Where the top of the rise lies in the sound.

## up_to

```rust
fn up_to(t: f32) -> f32
```

From 0 at the start to 1 at the top.

## stop

```rust
fn stop(t: f32, secs: f32) -> f32
```

The short fall after the top.

## riser

```rust
pub fn riser(m: &Make) -> Stereo
```

`riser`: noise and tones that climb and beat faster and faster.

## reverse

```rust
pub fn reverse(m: &Make) -> Stereo
```

`reverse`: a cymbal played backwards.
