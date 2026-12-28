# src-tauri/src/sound/dsp/level/press.rs

Things that make a mix denser.

## soft

```rust
pub fn soft(x: f32) -> f32
```

Rounds the top of a wave off, like tape.

## drive

```rust
pub fn drive(x: &mut Stereo, by: f32)
```

The same with a push before it, and the level kept.

## Press

```rust
pub struct Press {
    pub from_db: f32,
    pub ratio: f32,
    pub grab: f32,
    pub leave: f32,
}
```

A compressor for the sum: where it begins, how strong it is, and its two speeds.

## Press::run

```rust
pub fn run(&self, x: &mut Stereo)
```

Runs it over both sides together, so that nothing moves between left and right.

## make_way

```rust
pub fn make_way(x: &mut Stereo, at: &[usize], much: f32, secs: f32)
```

Turns a sound down at each of the given moments and lets it come back, so the drum has room.
