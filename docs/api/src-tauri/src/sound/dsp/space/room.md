# src-tauri/src/sound/dsp/space/room.rs

A room made of eight delay lines that feed each other, with walls that swallow highs. The lengths of the lines sway a little, so the room does not ring like metal.

## Room

```rust
pub struct Room {
    pub secs: f32,
    pub size: f32,
    pub dark: f32,
    pub before: f32,
    pub low_cut: f32,
}
```

How long it answers, how large it is, how dark, how late the first answer comes, and below which pitch it stays silent.

## Room::answer

```rust
pub fn answer(&self, x: &Stereo) -> Stereo
```

What the room gives back for a sound, without the sound itself.

## Line

```rust
struct Line {
    buf: Vec<f32>,
    at: usize,
}
```

One delay line.

## Smear

```rust
struct Smear {
    line: Line,
    long: usize,
}
```

Spreads a click before it goes into the room, so that it is not heard as single echoes.
