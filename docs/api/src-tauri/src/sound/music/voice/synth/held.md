# src-tauri/src/sound/music/voice/synth/held.rs

Voices that are held.

## Bed

```rust
struct Bed {
    env: Env,
    apart: &'static [f32],
    dark: f32,
    light: f32,
    q: f32,
    shake: (f32, f32),
    deep: f32,
}
```

How many saws there are, how far apart, and how they open.

## Bed::play

```rust
fn play(&self, n: &Note) -> Stereo
```

The sound of a note.

## pad

```rust
pub fn pad(n: &Note) -> Stereo
```

A soft pad.

## strings

```rust
pub fn strings(n: &Note) -> Stereo
```

Strings that swell.

## air

```rust
pub fn air(n: &Note) -> Stereo
```

Breath with a pitch.
