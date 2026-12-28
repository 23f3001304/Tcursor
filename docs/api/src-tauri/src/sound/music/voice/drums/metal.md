# src-tauri/src/sound/music/voice/drums/metal.rs

Metal and wood.

## METAL

```rust
const METAL: [f32; 6] = [2.0, 3.0, 4.16, 5.43, 6.79, 8.21];
```

The pitches that make metal sound like metal.

## hat

```rust
pub fn hat(h: &Hit, open: bool) -> Stereo
```

The hi-hat, closed or open.

## shaker

```rust
pub fn shaker(h: &Hit) -> Stereo
```

A shaker.

## jingles

```rust
fn jingles(out: &mut Stereo, c: &mut Chance, n: usize, (lo, hi): (f32, f32), loud: f32, secs: f32)
```

Small bells of a tambourine.

## tambourine

```rust
pub fn tambourine(h: &Hit) -> Stereo
```

A tambourine.

## fade

```rust
fn fade(out: &mut Stereo, secs: f32)
```

Lets the end go out.

## crash

```rust
pub fn crash(h: &Hit) -> Stereo
```

A cymbal.

## wood

```rust
pub fn wood(h: &Hit) -> Stereo
```

A wood block.

## clock

```rust
pub fn clock(h: &Hit) -> Stereo
```

The tick of a clock.
