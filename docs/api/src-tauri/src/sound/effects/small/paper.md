# src-tauri/src/sound/effects/small/paper.rs

Paper and pens.

## cracks

```rust
fn cracks(out: &mut Stereo, c: &mut Chance, hz: f32, most: f32, of: impl Fn(f32) -> f32)
```

The small crackles of paper.

## swish

```rust
pub fn swish(m: &Make) -> Stereo
```

`swish`.

## page

```rust
pub fn page(m: &Make) -> Stereo
```

`page`: a page is turned.

## marker

```rust
pub fn marker(m: &Make) -> Stereo
```

`marker`: a felt pen that draws.
