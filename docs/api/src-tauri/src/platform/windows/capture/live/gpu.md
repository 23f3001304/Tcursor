# src-tauri/src/platform/windows/capture/live/gpu.rs

The live capture of one target, without the cursor and without a border.

## Watcher

```rust
struct Watcher(Arc<Board>);
```

The handler of the capture: every frame goes to the `Shrink` on the board. The device is set to be used from two threads,
because the pictures are read back on the one that shows them.

## launch

```rust
fn launch<T: TryIntoCaptureItemWithType + Send + 'static>(item: T, board: Arc<Board>, max_w: u32) -> anyhow::Result<Control>
```

Starts the capture on a thread of the crate.

## Look

```rust
pub(super) struct Look { board: Arc<Board>, control: Option<Control>, shows: Option<JoinHandle<()>> }
```

A capture and the thread that shows its pictures. Dropping it ends both and waits for them.

## Look::open

```rust
pub fn open(target: &TargetId, max_w: u32) -> anyhow::Result<Self>
```

Fails where the capture cannot run; `start` in `mod.rs` then takes stills.

## Look::shown_to

```rust
pub fn shown_to(self, to: Changes) -> Self
```

Starts showing. Apart from `open`, so that `to` is still there for the stills when opening fails.
