# src-tauri/src/sound/music/voice/drums/dust.rs

The noise in a drum.

## Dust

```rust
pub struct Dust {
    pub loud: f32,
    pub from: f32,
    pub to: f32,
    pub fall: f32,
    pub at: f32,
}
```

Noise between two pitches, and how fast it is gone.

## dust

```rust
pub fn dust(out: &mut [f32], c: &mut Chance, d: &Dust)
```

Adds it.

## end

```rust
pub fn end(x: &mut [f32], secs: f32)
```

Lets the end of a sound go out.

## wide

```rust
pub fn wide(secs: f32, body: &[f32], c: &mut Chance, all: &[Dust]) -> Stereo
```

A drum whose noise differs on both sides, so it is wide without moving.
