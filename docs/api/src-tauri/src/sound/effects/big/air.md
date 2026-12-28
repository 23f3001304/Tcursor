# src-tauri/src/sound/effects/big/air.rs

A whoosh is noise with a moving colour, a body under it, and a way from one side to the other.

## Pass

```rust
struct Pass {
    top: f32,
    hz: [f32; 3],
    rise: f32,
    leave: f32,
    pan: [f32; 2],
    room: f32,
}
```

What tells one whoosh from another.

## pass

```rust
fn pass(m: &Make, name: &str, p: Pass) -> Stereo
```

Makes a whoosh from that.

## short

```rust
pub fn short(m: &Make) -> Stereo
```

`whoosh`.

## long

```rust
pub fn long(m: &Make) -> Stereo
```

`whoosh-long`.

## turn

```rust
pub fn turn(m: &Make) -> Stereo
```

`whoosh-turn`, which turns around and comes back.

## whip

```rust
pub fn whip(m: &Make) -> Stereo
```

`whip`, very fast and dry.
