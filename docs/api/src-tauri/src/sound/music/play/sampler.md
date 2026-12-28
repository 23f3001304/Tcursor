# src-tauri/src/sound/music/play/sampler.rs

Makes every sound once and lays it as often as it is played. That is what makes music fast enough.

## round

```rust
fn round(x: f32, fine: f32) -> f32
```

Rounds a value, so that nearly equal notes share a sound.

## Same

```rust
struct Same([u64; 3]);
```

What makes two sounds the same.

## rounded

```rust
fn rounded(e: &Event) -> Event
```

An event with rounded values.

## same

```rust
fn same(e: &Event) -> Same
```

Its mark.

## sound

```rust
fn sound(e: &Event, kit: Kit, tune: f32) -> Stereo
```

Makes the sound of an event.

## Sampler

```rust
pub struct Sampler(HashMap<Same, Stereo>);
```

All sounds of a piece.

## Sampler::fill

```rust
pub fn fill(events: &[Event], kit: Kit, tune: f32) -> Self
```

Makes everything a piece needs, on all processors.

## Sampler::lay

```rust
pub fn lay(&self, e: &Event, over: &mut Stereo)
```

Lays one event into a sound. A struck voice is stopped here, not in its sound.
