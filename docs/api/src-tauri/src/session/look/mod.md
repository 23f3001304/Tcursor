# src-tauri/src/session/look/mod.rs

The live picture of what is going to be recorded, handed to the recorder card. The page asks for one picture after the other
(`src/hud/preview/pictures/watch.ts`), so a slow page gets fewer pictures and not a queue of old ones.

## Newest

```rust
struct Newest { picture: Arc<Mutex<Option<TargetPicture>>>, news: Turn<Receiver<()>> }
```

The newest picture. One that nobody fetched in time makes room for the next.

## Newest::new

```rust
fn new() -> (Self, OnPicture)
```

The place for the pictures, and what the capture calls with each.

## Newest::next

```rust
async fn next(&self) -> Option<TargetPicture>
```

Waits for a picture that was not fetched before. `None` once there are no more.

## LookSession

```rust
pub struct LookSession(Mutex<Now>);
```

Managed state. There is one look at a time and the highest number wins, because commands may overtake each other: the page
can ask to stop a look before the request that opened it was handled.

## LookSession::clear

```rust
fn clear(&self, id: u64, from: u64) -> Result<Option<Look>, String>
```

Takes away look `id` or the one before it, and lets in only number `from` and up. What it returns is dropped by the caller
without the lock, because that waits for the capture to end.

## LookSession::open

```rust
fn open(&self, id: u64, capture: &dyn CapturePort, target: &TargetId, max_w: u32) -> Result<(), String>
```

Ends the look before it and starts this one. If a newer one came meanwhile, this one is dropped again.

## LookSession::close

```rust
fn close(&self, id: u64)
```

Ends look `id`, and refuses it if it only arrives now.

## LookSession::newest

```rust
fn newest(&self, id: u64) -> Option<Arc<Newest>>
```

## look_open

```rust
#[tauri::command]
pub async fn look_open(id: u64, target: String, max_w: u32, app: tauri::AppHandle) -> Result<(), String>
```

## look_next

```rust
#[tauri::command]
pub async fn look_next(id: u64, app: tauri::AppHandle) -> Result<Response, String>
```

The next picture as a JPEG, as soon as something changed. The bytes go over as they are, not as text. Empty once there are no
more.

## look_stop

```rust
#[tauri::command]
pub async fn look_stop(id: u64, app: tauri::AppHandle) -> Result<(), String>
```
