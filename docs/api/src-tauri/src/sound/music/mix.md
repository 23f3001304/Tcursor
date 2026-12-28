# src-tauri/src/sound/music/mix.rs

Puts all sounds of a piece together, like a mixing desk: each group at its place, less of it while the deep drum sounds, a room and an echo that all share, and a master at the end.

## LOUD

```rust
pub const LOUD: f32 = -14.0;
```

How loud every finished piece is, in LUFS.

## Desk

```rust
struct Desk<'a> {
    style: &'a Style,
    events: &'a [Event],
    all: &'a Sampler,
    kicks: Vec<f32>,
    beat: f32,
}
```

The style, all events and all sounds.

## Desk::group

```rust
fn group(&self, k: usize, (from, to): (f32, f32), len: usize, told: Option<f32>) -> (Stereo, f32)
```

One group of a stretch.

## Desk::stretch

```rust
fn stretch(&self, (from, to): (f32, f32), len: usize, told: Option<Gains>) -> (Stereo, Gains)
```

All groups with their room and echo.

## master

```rust
fn master(x: &mut Stereo, style: &Style, way: &Way)
```

The balance of low and high, a little glue and drive, the end, the loudness and the limiter.

## ending

```rust
fn ending(x: &mut Stereo, way: &Way)
```

Lets the last chord go.

## stretches

```rust
fn stretches(way: &Way) -> Vec<(f32, f32)>
```

Cuts a long piece into parts of two minutes at most, so it does not fill the memory.

## mix

```rust
pub fn mix(style: &Style, way: &Way, events: &[Event], all: &Sampler) -> Stereo
```

The finished piece.
