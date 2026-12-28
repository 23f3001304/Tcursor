# src-tauri/src/sound/effects/long/beds.rs

Beds that lie under a scene and never repeat.

## hush

```rust
fn hush(m: &Make, name: &str, hz: f32) -> Stereo
```

Noise that breathes.

## room_tone

```rust
pub fn room_tone(m: &Make) -> Stereo
```

`room-tone`: the quiet of a room.

## hum

```rust
pub fn hum(m: &Make) -> Stereo
```

`hum`: a machine far away.
