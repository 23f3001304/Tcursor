# src-tauri/src/sound/effects/small/bright.rs

Small bells and glass, for signs.

## struck

```rust
fn struck(hz: f32, parts: &[(f32, f32, f32)], secs: f32) -> Vec<f32>
```

Adds one struck bell or glass.

## ping

```rust
pub fn ping(m: &Make) -> Stereo
```

`ping`.

## tune

```rust
fn tune(m: &Make, first: f32, notes: &[(f32, f32)], parts: &[(f32, f32, f32)], room: f32) -> Stereo
```

Several notes, one after the other.

## success

```rust
pub fn success(m: &Make) -> Stereo
```

`success`: up, and home.

## error

```rust
pub fn error(m: &Make) -> Stereo
```

`error`: down, and dull. It is not a buzzer.

## sparkle

```rust
pub fn sparkle(m: &Make) -> Stereo
```

`sparkle`: many small notes of a five-note scale.
