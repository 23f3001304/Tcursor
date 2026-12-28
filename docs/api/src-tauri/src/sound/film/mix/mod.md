# src-tauri/src/sound/film/mix/mod.rs

Lays the sounds over each other and turns them down while somebody speaks.

## Ducking

```rust
pub struct Ducking {
    curve: Vec<f32>,
    deep_db: f32,
}
```

How deep the music goes and when.

## Ducking::of

```rust
pub fn of(speech: &Speech, secs: f64) -> Self
```

From where somebody speaks and how loud: 7 dB under the voice, but between -20 and -31 LUFS.

## Ducking::at

```rust
fn at(&self, i: usize) -> f32
```

How far it is down at a moment.

## Fades

```rust
struct Fades {
    first: f32,
    last: f32,
    len: usize,
}
```

The fades of a block.

## Fades::at

```rust
fn at(&self, i: usize) -> f32
```

Their factor at a moment.

## lay

```rust
pub fn lay(over: &mut Stereo, p: &Placed, x: &Stereo, duck: &Ducking)
```

Adds one sound. Under speech music also gets a little quieter where words are understood, around 2.3 kHz. An effect goes down by about a third of what the music does.

## finish

```rust
pub fn finish(x: &mut Stereo)
```

Keeps the sum under -1 dB.
