# src-tauri/src/sound/dsp/tone/ring.rs

Things that were struck and ring.

## ring

```rust
pub fn ring(out: &mut [f32], hz: f32, amp: f32, secs: f32)
```

Adds one partial that falls to a third in a time.

## rings

```rust
pub fn rings(out: &mut [f32], hz: f32, parts: &[(f32, f32, f32)])
```

Adds many of them.

## Drop

```rust
pub struct Drop {
    pub from: f32,
    pub to: f32,
    pub sink: f32,
    pub rise: f32,
    pub fall: f32,
    pub drive: f32,
}
```

A deep tone that begins higher and sinks: a drum skin, a low hit.

## Drop::play

```rust
pub fn play(&self, n: usize) -> Vec<f32>
```

Its samples.
