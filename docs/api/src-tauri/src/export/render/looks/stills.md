# src-tauri/src/export/render/looks/stills.rs

Other moments of the recording for looks that show them, decoded once and kept, with the privacy masks applied.

## KEPT

```rust
const KEPT: usize = 16;
```

How many pictures each of the two lists keeps.

## Film

```rust
pub struct Film { pub path: PathBuf, pub crop: Option<(u32, u32)>, pub dims: (u32, u32) }
```

Where the recording is and its shape.

## Kept

```rust
type Kept = Vec<(u32, Arc<Vec<u8>>)>;
```

Pictures by time.

## Stills

```rust
pub struct Stills { pub film: Film, pub masks: Vec<EffectRegion>, raw: Kept, shown: Kept, rev: u64 }
```

`raw` are the decoded pictures, `shown` the same with the masks. `masks` are on the recording's own clock.

## found

```rust
fn found(kept: &Kept, ms: u32) -> Option<Arc<Vec<u8>>>
```

The kept picture for `ms`.

## keep

```rust
fn keep(kept: &mut Kept, ms: u32, px: Arc<Vec<u8>>)
```

Adds one, dropping the oldest at `KEPT`.

## Stills::changed

```rust
pub fn changed(&mut self, rev: u64)
```

The masks or looks changed: the masked pictures are made again. The decoded ones stay.

## Stills::raw

```rust
fn raw(&mut self, ms: u32) -> Option<Arc<Vec<u8>>>
```

The recording's picture at `ms` (`screen_at`). A decode error is logged.

## Stills::at

```rust
pub fn at(&mut self, ms: u32) -> Option<Still>
```

The still for `ms` with the privacy masks of that moment, so what is blurred or pixelated in the video is hidden in its stills too.

## FrameRenderer::stills_of

```rust
pub(super) fn stills_of(&mut self, wanted: &[u32]) -> Vec<Still>
```

The stills of a plan. Every look finds its own by their place in the list, so for one that cannot be decoded another one stands in. Empty when none can.
