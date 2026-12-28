# src-tauri/src/sound/music/voice/synth/bass.rs

Basses. Below about 150 Hz they stand in the middle, whatever else they do.

## Low

```rust
struct Low {
    env: Env,
    pure: f32,
    saws: f32,
    apart: f32,
    rest: f32,
    up: f32,
    shuts: f32,
    drive: f32,
}
```

What makes one bass different from another.

## Low::play

```rust
fn play(&self, n: &Note) -> Stereo
```

The sound of a note.

## sub

```rust
pub fn sub(n: &Note) -> Stereo
```

A plain deep tone.

## round

```rust
pub fn round(n: &Note) -> Stereo
```

Soft, with a little of everything.

## deep

```rust
pub fn deep(n: &Note) -> Stereo
```

Slow and dark.

## pulse

```rust
pub fn pulse(n: &Note) -> Stereo
```

Hard and short.
