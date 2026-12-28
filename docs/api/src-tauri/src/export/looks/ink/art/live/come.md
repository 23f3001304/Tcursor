# src-tauri/src/export/looks/ink/art/live/come.rs

How far something has come at a time: the keys of a number, and the ways in and out of a part.

## led

```rust
pub fn led(keys: &[Key], t: f32, len: f32) -> f32
```

The value of keys at a time. Before the first key its value holds, after the last its value. A key earlier than the one before it counts as at the same time.

## usual

The curve of a way in that names none: even for a fade, smooth for drawing, wiping and soft, a small overshoot for a pop, out for the rest.

## coming

```rust
pub fn coming(m: &Move, t: f32, late: f32) -> (f32, f32)
```

How far a part is in at `t`, with and without the curve. `late` is added to `at`.

## leaving

```rust
pub fn leaving(m: &Move, left: f32, late: f32) -> f32
```

1 while it is all there, 0 when it is gone. `left` is the time until the end. A curve that swings past its end is replaced by a plain one.
