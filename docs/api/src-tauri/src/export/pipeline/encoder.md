# src-tauri/src/export/pipeline/encoder.rs

The thread between the frame loop and `ExportSink`, and the guard of the unfinished video.

## Draft

```rust
pub(super) struct Draft(pub PathBuf);
```

An unfinished video. It never outlives the export that was writing it.

## Draft::path

```rust
pub fn path(&self) -> &Path
```

Its path.

## Draft::drop

```rust
fn drop(&mut self)
```

Removes the file.

## Encoder

```rust
pub(super) struct Encoder { tx, dropped, thread }
```

The thread that hands finished pictures to the encoder.

## Encoder::start

```rust
pub fn start(mut sink: ExportSink) -> Self
```

Starts the thread behind a channel of 2 frames. It waits for each GPU frame (`Rendered::read`) and pushes it, then finishes the sink when the channel closes.

## Encoder::send

```rust
fn send(&self, _j: usize, frame: Rendered) -> bool
```

`Encoder`'s `Sink` implementation, which the frame loop calls. It queues a frame, blocking while the channel is full. False once the thread has stopped; `finish` says why.

## Encoder::finish

```rust
pub fn finish(mut self) -> Result<()>
```

Closes the channel, joins the thread and returns its result.

## Encoder::drop

```rust
fn drop(&mut self)
```

Without `finish`: the queued pictures are thrown away and the thread joined, which drops the sink and stops ffmpeg.
