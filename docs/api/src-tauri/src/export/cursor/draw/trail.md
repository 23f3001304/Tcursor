# src-tauri/src/export/cursor/draw/trail.rs

The pointer's recent positions and the motion streak drawn from them. It works in time, not frames, so 30 and 60 fps give the same streak.

## TRAIL_MS

```rust
pub const TRAIL_MS: f32 = 100.0;
```

How far back the streak reaches.

## Spot

```rust
struct Spot { ms: f32, x: f32, y: f32 }
```

One position at one time.

## Trail

```rust
pub struct Trail(VecDeque<Spot>);
```

The positions of the last `TRAIL_MS`, oldest first.

## Trail::clear

```rust
pub fn clear(&mut self)
```

Forgets the history; used when the camera is reset for a seek.

## Trail::reach

```rust
pub fn reach(&mut self, ms: u32, (x, y): (f32, f32))
```

Adds a position. Positions at or after `ms` are removed first, and all but one of those older than `TRAIL_MS` are dropped.

## Trail::head

```rust
pub fn head(&self) -> Option<(f32, f32)>
```

The newest position.

## Trail::smear

```rust
pub fn smear(&self, size_px: f32, blur: f32) -> Vec<((f32, f32), f32)>
```

Positions and alphas of the copies that draw the streak, oldest first; empty when `blur` is 0 or less. Copies are about 0.08 of the cursor size apart (at least 1.5 px, at most about 40 of them), so they read as one stroke. Each copy's alpha is chosen so the overlapping copies reach the same darkness at any spacing, and it fades with age.
