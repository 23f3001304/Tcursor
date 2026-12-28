# src-tauri/src/export/play/roll.rs

Makes the pictures of a run: the export's frame loop on a small renderer, with threads that turn each frame into a JPEG.

## PACKERS

```rust
const PACKERS: usize = 4;
```

How many threads encode JPEGs.

## LEAP

```rust
const LEAP: u32 = 10;
```

How far past the playhead drawing starts again after it fell behind.

## Stage

```rust
pub(crate) struct Stage { paths: ProjectPaths, view: DraftView }
```

A renderer that stays open between runs, because opening it is the slow part.

## ToViewer

```rust
struct ToViewer<'a> { reel: &'a Reel, tx: SyncSender<(u32, Rendered)>, from: Cell<u32> }
```

The frame loop's `Sink` for a player.

## ToViewer::send

```rust
fn send(&self, j: usize, frame: Rendered) -> bool
```

Hands the frame to the packers. False once none is left.

## ToViewer::wants

```rust
fn wants(&self, j: usize) -> bool
```

Frames the viewer has already passed are not drawn. Once the drawing is behind, it starts again `LEAP` frames past the playhead.

## packed

```rust
fn packed(j: u32, frame: Rendered, dims: (u32, u32)) -> Picture
```

The frame number as 4 little-endian bytes, then the JPEG.

## pack

```rust
fn pack(rx: Arc<Mutex<Receiver<(u32, Rendered)>>>, tx: Sender<Picture>, dims: (u32, u32))
```

One packer thread. Only the packers hold the receiving end, so when the last one leaves because nobody takes pictures any more, the renderer's send fails instead of waiting.

## Stage::open

```rust
pub fn open(paths: &ProjectPaths, doc: &EditDoc, system: &dyn SystemPort) -> Result<Stage>
```

A renderer for the edit, no larger than `PREVIEW_LONG_EDGE`.

## Stage::fits

```rust
pub fn fits(&self, folder: &str, doc: &EditDoc) -> bool
```

Whether this renderer can serve the folder and edit without being opened again.

## Stage::roll

```rust
pub fn roll(&mut self, doc: &EditDoc, reel: &Reel) -> Result<()>
```

Shows `doc`, then runs `frame_loop::run` over the 60 fps plan from `reel.from`, taking BGRA. At the first frame it fetches what is still blending out (`hold_left`, `from_before`), so a run that starts inside a dissolve or change-over shows it. A stopped run is not an error.

### Effects that look back

When playing begins in the middle, `arrive` draws the pictures from before it that an effect needs, and the camera is then set back. Otherwise the kept pictures are only forgotten.
