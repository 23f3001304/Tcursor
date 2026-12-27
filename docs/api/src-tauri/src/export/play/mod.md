# src-tauri/src/export/play/mod.rs

The playing preview: the export's own renderer draws the pictures the stage shows while the video plays, small and as JPEG, a little ahead of the playhead. `reel` holds the finished ones and `roll` makes them.

## FPS

```rust
pub(crate) const FPS: u32 = 60;
```

The frame rate the pictures are drawn at.

## PlaySession

```rust
#[derive(Default)]
pub struct PlaySession { now: Mutex<Option<Arc<Reel>>>, stage: WarmSlot<Stage> }
```

Managed Tauri state: the run that is on and the renderer that is kept between runs.

## PlaySession::begin

```rust
fn begin(&self, next: &Arc<Reel>) -> Result<Option<Arc<Reel>>, String>
```

Makes `next` the run that is on and returns the one that has to make room. Commands may overtake each other, so a run with a lower id than the one there is turned down.

## PlaySession::end

```rust
fn end(&self, id: u64) -> Option<Arc<Reel>>
```

Takes out the run only if it has this id, so a late stop cannot stop a newer run.

## PlaySession::reel

```rust
fn reel(&self, id: u64) -> Option<Arc<Reel>>
```

The run that is on, if it has this id.

## PlaySession::roll

```rust
pub(crate) fn roll(&self, reel: &Reel, folder: &str, system: &dyn SystemPort) -> Result<(), String>
```

Draws until the end or until the reel is stopped. It reuses the warm `Stage` when the folder and the built-in settings still fit, else opens a new one. Two runs never draw at once: the second waits for the first to put the stage back.

## play_open

```rust
#[tauri::command]
pub async fn play_open(id: u64, folder: String, out_ms: u32, app: tauri::AppHandle) -> Result<(), String>
```

Starts a run from `out_ms`, stopping the older one first, and returns while a thread draws. An error from drawing reaches the next `play_next`.

## play_next

```rust
#[tauri::command]
pub async fn play_next(id: u64, out_ms: u32, app: tauri::AppHandle) -> Result<Response, String>
```

The next ready picture: its frame number as 4 little-endian bytes, then a JPEG. `out_ms` is where the viewer is now. The answer is empty once there are no more, or when `id` is not the run that is on.

## play_stop

```rust
#[tauri::command]
pub async fn play_stop(id: u64, app: tauri::AppHandle) -> Result<(), String>
```

Stops the run with this id.
