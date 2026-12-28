# src-tauri/src/export/looks/made/time/clock.rs

The clock of a written effect. It stands alone so that the flashes of a film can be worked out ahead of time with the same numbers.

## STEPS

How many pictures a second the name `frame` counts for an effect without a pace of its own: 30.

## Beat

```rust
pub struct Beat { pub t: f32, pub frame: f32, pub k: f32, pub p: f32 }
```

Seconds since the beginning, number of the picture, how far through the block and how far in.

## there

```rust
fn there(m: &Made, run: f32, len: f32, whole: bool) -> f32
```

How far the effect is in, 0 to 1, from its `come` and `go` times and easing. In a block too short for both they are shortened. An effect on the whole video is always 1.

## Beat::of

```rust
pub fn of(m: &Made, run: f32, len: f32, whole: bool) -> Beat
```

The clock `run` seconds into a block of `len` seconds. With `fps` above 0 it moves in steps, like drawn animation.
