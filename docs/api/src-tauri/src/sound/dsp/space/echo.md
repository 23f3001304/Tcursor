# src-tauri/src/sound/dsp/space/echo.rs

An echo that goes from one side to the other.

## Echo

```rust
pub struct Echo {
    pub secs: f32,
    pub again: f32,
    pub low: f32,
    pub high: f32,
}
```

The time between two echoes, how much comes back, and its colour.

## Echo::answer

```rust
pub fn answer(&self, x: &Stereo) -> Stereo
```

The echoes of a sound, without the sound itself.
