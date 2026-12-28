# src-tauri/src/export/looks/plan/seen.rs

What a look knows about the pointer and the picture around it, in units of the window.

## HIT_SECS

```rust
pub const HIT_SECS: f32 = 2.6;
```

How long a click is remembered, in seconds.

## speed

```rust
pub(super) fn speed(m: &Moment, u: &Units) -> P2
```

How fast the pointer moves, in units a second. Nothing without a frame before.

## hits

```rust
pub(super) fn hits(m: &Moment, u: &Units, from: f32) -> Vec<Hit>
```

The last clicks since `from`, the newest first.

## clicks

```rust
pub(super) fn clicks(m: &Moment, u: &Units, from: f32) -> Vec<Hit>
```

Every click since `from`, the first one first.

## room

```rust
pub(super) fn room(m: &Moment, u: &Units) -> [f32; 4]
```

The edges of the whole picture: left, top, right, bottom.
