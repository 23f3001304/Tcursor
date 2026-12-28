# src-tauri/src/make/clean/cut.rs

Cuts out a thing on a plain ground without a model: takes the ground away from the edge inwards, with its shadow and through holes, and solves the opacity and the own colour of every edge pixel, so that no light rim stays. A shiny grey thing can lose a few pixels at its edge where it looks like a shadow; BiRefNet does not have this limit.

## Tone

```rust
type Tone
```

A colour.

## SAME

```rust
const SAME: f32
```

Closer than this is ground.

## SURE

```rust
const SURE: f32
```

Further than this is the thing.

## HOLE

```rust
const HOLE: f32
```

How plain a closed place must be to be a hole.

## RIM

```rust
const RIM: usize
```

Within so many pixels a hole turns into the thing.

## AROUND

```rust
const AROUND: f32
```

For this part of its rim.

## DUST

```rust
const DUST: usize
```

The smallest part that is kept, as a part of the picture.

## SOFT

```rust
const SOFT: usize
```

How wide an edge is.

## DARKEST

```rust
const DARKEST: f32
```

The darkest shadow that is taken away.

## SHADOW_TINT

```rust
const SHADOW_TINT: f32
```

How much its colour may differ from the ground's.

## NOISE

```rust
const NOISE: f32
```

So much brighter a pixel may be than the one before and still not count as brighter.

## GENTLE

```rust
const GENTLE: f32
```

How much a shadow may change from pixel to pixel.

## STEEP

```rust
const STEEP: f32
```

How much it may change close to the thing.

## BAND

```rust
const BAND: usize
```

How thin that part is.

## Work

```rust
struct Work<'a>
```

The picture, the ground, and how far each pixel is from it.

## tone

```rust
fn tone(p: &Pixels, i: usize) -> Tone
```

The colour of a pixel.

## Work::beside

```rust
fn beside(&self, i: usize) -> impl Iterator<Item = usize>
```

The four pixels beside one.

## Work::on

```rust
fn on(&self, i: usize, from: usize, step: f32) -> bool
```

Whether the ground goes on from one pixel to the next, also in a shadow.

## Work::flood

```rust
fn flood(&self, mut line: Vec<usize>, bare: &mut [bool], step: f32, most: usize)
```

Spreads over the ground from some pixels.

## Work::hole

```rust
fn hole(&self, one: &[usize]) -> bool
```

Whether a closed place is a hole.

## Work::bare

```rust
fn bare(&self) -> Vec<bool>
```

Where the ground is seen.

## Work::steps

```rust
fn steps(&self, from: &[bool], most: usize) -> Vec<usize>
```

How far each pixel is from the ground.

## Work::sides

```rust
fn sides(&self, i: usize, steps: &[usize]) -> [Option<Tone>; 2]
```

The colours of the thing and of the ground beside an edge pixel.

## Work::soft

```rust
fn soft(&self, i: usize, steps: &[usize]) -> [u8; 4]
```

The own colour and opacity of an edge pixel.

## cut

```rust
pub fn cut(p: &Pixels) -> Option<Pixels>
```

The whole way. `None` when the ground is not plain.

## dusted

```rust
fn dusted(work: &Work, out: &mut Pixels)
```

Takes away crumbs.
