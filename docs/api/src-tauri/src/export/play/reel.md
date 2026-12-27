# src-tauri/src/export/play/reel.rs

One run of pictures from one moment on: the channel the finished pictures wait in, the viewer's position and the stop flag. The stage pulls, so the stage sets the pace.

## READY

```rust
const READY: usize = 3;
```

Pictures that wait to be fetched. The stage keeps its own supply on top of these.

## Picture

```rust
pub(crate) type Picture = Result<Vec<u8>, String>;
```

A packed picture, or why drawing failed.

## frame_of

```rust
pub(crate) fn frame_of(out_ms: u32) -> u32
```

The number of the frame that shows at `out_ms`.

## Reel

```rust
pub(crate) struct Reel { pub id: u64, pub from: u32, at, stop, tx, rx }
```

`from` is the first frame to draw. `at` is the frame the viewer is looking at.

## Reel::new

```rust
pub fn new(id: u64, out_ms: u32) -> Reel
```

A run that starts at `out_ms`.

## Reel::sender

```rust
pub fn sender(&self) -> Option<Sender<Picture>>
```

Where to put pictures; `None` after `end`.

## Reel::end

```rust
pub fn end(&self, how: Result<(), String>)
```

Drops the reel's own sender, so `next` returns `None` once the queue is empty, and passes an error on first.

## Reel::at

```rust
pub fn at(&self) -> u32
```

The frame the viewer last reported.

## Reel::stopped

```rust
pub fn stopped(&self) -> bool
```

Whether `stop` was called.

## Reel::flag

```rust
pub fn flag(&self) -> &AtomicBool
```

The stop flag, for the frame loop.

## Reel::next

```rust
pub async fn next(&self, out_ms: u32) -> Result<Option<Vec<u8>>, String>
```

Records the viewer's position and waits for the next picture. `None` when there are no more.

## Reel::stop

```rust
pub async fn stop(&self)
```

Sets the flag and closes the receiving end. The flag goes up before the wait for the lock: someone may hold it while waiting for a picture, and only the end of the drawing lets them go.
