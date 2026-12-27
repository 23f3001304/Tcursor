# src-tauri/src/export/looks/core/clock.rs

The time inside one block. A story is written for a fixed length; this maps the real time of a block onto it.

## Clock

```rust
pub struct Clock { pub t: f32, pub run: f32, pub len: f32, pub long: f32 }
```

`t` is the story time, `run` the real seconds since the block began, `len` the block and `long` the story. Use `t` for coming and going, and `run` for movement that never ends.

## Clock::new

```rust
pub fn new(run: f32, len: f32, long: f32, mid: (f32, f32)) -> Clock
```

`mid` marks where the arrival ends and the leaving starts. A longer block keeps both at natural speed and stretches the middle. A shorter one has no middle and plays both faster.

## Clock::sway

```rust
pub fn sway(&self, secs: f32, by: f32) -> f32
```

A sine swing of size `by` that repeats every `secs` real seconds.

## Clock::part

```rust
pub fn part(&self) -> f32
```

How far through the block we are, 0 to 1.

## Clock::through

```rust
pub fn through(&self) -> f32
```

The progress of a change-over. It reaches 1 one frame before the end, so the last frame shows only the next clip.

## Clock::steady

```rust
pub fn steady(&self, from: f32, to: f32) -> f32
```

0 to 1 across the whole rest of the block, with a soft start and stop. For travel, which must not leap over a stretched or missing middle as `t` would. `from` and `to` are story seconds, and a long block moves `to` later.

## Clock::moves

```rust
pub fn moves(&self, from: f32, to: f32, gap: f32, takes: f32) -> f32
```

The number of steps taken so far, about one every `gap` seconds, each with a soft movement. The total is always a multiple of five, so five screens end on the first one.

## Clock::rounds

```rust
pub fn rounds(&self, secs: f32) -> f32
```

How many whole rounds of `secs` fit into the block, at least one.

## Clock::edge

```rust
pub fn edge(&self, secs: f32) -> f32
```

0 to 1 within the first and last `secs` of the block, 1 between.
