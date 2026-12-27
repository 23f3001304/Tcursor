# src-tauri/src/platform/windows/capture/live/mod.rs

A target shown live while nothing is recorded: the picture in the recorder card.

The card used to ask for a still every two seconds, so it showed something that was no longer there. Here Windows says when
something changed (Windows Graphics Capture), the graphics card makes the frame small, and only the small picture is read
back. A screen on which nothing moves costs nothing.

## Changes

```rust
struct Changes { show: OnPicture, last: Option<TargetPicture> }
```

Passes a picture on only if it is not the one before. *Why:* the card is itself on the screen. Drawing the same picture
again would make the screen change, which would bring the next picture, without end.

## Changes::put

```rust
fn put(&mut self, picture: Option<TargetPicture>)
```

`None` is a picture that could not be taken, and is left out.

## Changes::over

```rust
fn over(&mut self)
```

The target is gone.

## start

```rust
pub(super) fn start(target: &TargetId, max_w: u32, show: OnPicture) -> Result<Box<dyn Send>, String>
```

The live capture, or stills where that does not work: Windows 10 cannot hide the yellow line around what is captured, and
some machines have no graphics card to capture with. `Err` when the target does not exist.

Tests in `live_tests.rs`, among them one that really captures a small window of its own.
