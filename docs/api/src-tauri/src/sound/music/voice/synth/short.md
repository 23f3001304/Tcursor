# src-tauri/src/sound/music/voice/synth/short.rs

Short voices whose filter shuts quickly.

## Shut

```rust
struct Shut {
    env: Env,
    apart: &'static [f32],
    rest: f32,
    up: f32,
    shuts: f32,
    q: f32,
}
```

How far it opens and how fast it shuts.

## Shut::play

```rust
fn play(&self, n: &Note) -> Stereo
```

The sound of a note.

## pluck

```rust
pub fn pluck(n: &Note) -> Stereo
```

A small pluck.

## stab

```rust
pub fn stab(n: &Note) -> Stereo
```

A short chord.
