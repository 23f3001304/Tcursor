# src-tauri/src/ai/director/tools/proof.rs

What a script made, as pictures for the AI that wrote it.

## MOST

```rust
const MOST: usize = 4;
```

The most things of one run that are shown.

## MOMENTS

```rust
const MOMENTS: [f32; 6]
```

Which moments of a film are shown, from its first picture to its last.

## GROUND

```rust
const GROUND: f32 = 128.0;
```

The grey under what is see-through.

## frame

```rust
fn frame(i: &Image) -> Frame
```

A picture of the shelf on the grey ground.

## moments

```rust
fn moments(a: &Asset) -> Vec<f32>
```

The seconds to show: six for a film, one for all else.

## proof

```rust
pub(super) fn proof(ids: &[String]) -> Vec<Vec<u8>>
```

One sheet for each thing: a still as it is, a film as six of its moments with their time.
