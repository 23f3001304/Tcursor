# src-tauri/src/session/record/keep/keeper.rs

Saves a take while it runs.

## GAP

```rust
pub const GAP: Duration = Duration::from_secs(2);
```

How long it waits between two saves. The wait grows to `REST` (50) times what the last save took, so a very long take on a slow disk still spends at most a fiftieth of the time saving.

## Keeper

```rust
pub(crate) struct Keeper { stop: Sender<()>, thread: JoinHandle<()> }
```

The thread and the way to end it.

## Running::so_far

```rust
fn so_far(&self) -> SoFar
```

Copies what the take has: the inputs (`so_far` of the three input ports), the times of its pictures (`VideoSink::frame_times`) and its source switches.

## Keeper::start

```rust
pub fn start(take: Arc<Mutex<Option<Running>>>, gap: Duration) -> Option<Self>
```

Every `gap`: copies under the recorder's lock, lets go of it, then writes (`Inputs::save`, `save_sync`, `settle`). *Why in that order:* Pause and Stop wait for the same lock, and a slow disk must not hold them up. Ends by itself when there is no take any more.

## Keeper::stop

```rust
pub fn stop(self)
```

Ends the thread and waits for a save that is under way. `stop_take` calls it before it writes the final files. Otherwise an older copy could land on top of them.

### Used by

- `src-tauri/src/session/record/recorder.rs` - started with the take.
- `src-tauri/src/session/record/recorder_stop.rs` - ended first.

### Behaviors

- `a_running_take_is_on_the_disk_before_it_is_stopped`
