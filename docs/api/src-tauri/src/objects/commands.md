# src-tauri/src/objects/commands.rs

What the editor can ask for: finding shapes, and a look at one object. Everything runs beside the window.

## desk

```rust
fn desk() -> Arc<Desk>
```

The one desk of this window.

## aside

```rust
async fn aside<T: Send + 'static>(f: impl FnOnce(&Bench) -> Result<T, String> + Send + 'static) -> Result<T, String>
```

Runs work that takes a while on a thread of its own, with the user's folders.

## objects_find

```rust
pub async fn objects_find(app: tauri::AppHandle, folder: PathBuf, objects: Vec<Object>, again: Option<String>) -> Result<State, String>
```

Gives the desk the objects as they are now. It answers at once with what is there, and the event `objects-now` tells how it goes on. `again` is the id of one that was given up.

## objects_stop

```rust
pub fn objects_stop()
```

Leaves off what is being looked for.

## objects_tidy

```rust
pub async fn objects_tidy(folder: PathBuf, objects: Vec<Object>) -> Result<(), String>
```

Deletes the shapes that belong to no object any more. The editor calls it when it opens a project, never later, so that every step back still has its shapes.

## Lit

```rust
pub struct Lit { object: Object, shape: Option<String> }
```

An object with everything that was read off the picture, and its shape as a white picture to lay over the recording.

## object_glimpse

```rust
pub async fn object_glimpse(folder: PathBuf, object: Object, corners: bool) -> Result<Lit, String>
```

What somebody points at, in the one picture of that moment. With `corners` the exact sides of a box and how round it is are read off the picture.
