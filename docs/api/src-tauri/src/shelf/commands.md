# src-tauri/src/shelf/commands.rs

The shelf for the editor. All commands work on the user's own shelf, on a blocking thread.

## Shown

```rust
pub struct Shown { pub asset: Asset, pub thumb: Option<PathBuf> }
```

An asset with the path of its small picture. In JSON the fields of the asset lie flat.

## shown

An asset with its thumbnail, if the file exists.

## apart

Runs a job on the user's shelf away from the async threads.

## asset_list

Every asset, the newest first.

## asset_photos

```rust
pub async fn asset_photos() -> Result<Vec<Shown>, String>
```

The photographs that come with TCursor. They have no folder and no small picture, so the editor draws them.

## asset_add

```rust
pub async fn asset_add(path: String) -> Result<Shown, String>
```

Puts a file on the shelf (`add/mod.md`).

## Dropped

```rust
pub struct Dropped { pub assets: Vec<Shown>, pub missed: Option<String> }
```

What was dropped and is on the shelf now, and why something else is not.

## asset_lay

```rust
pub async fn asset_lay(request: tauri::ipc::Request<'_>) -> Result<(), String>
```

One dropped file. Its bytes are the body of the call; the headers `batch` and `nth` say which one it is.

## asset_dropped

```rust
pub async fn asset_dropped(batch: String, names: Vec<String>) -> Result<Dropped, String>
```

All files of the batch are there: puts them on the shelf (`add/dropped.md`).

## asset_keep

```rust
pub async fn asset_keep(art: Art, name: String) -> Result<Shown, String>
```

Keeps a graphic as a drawing.

## asset_rename

```rust
pub async fn asset_rename(id: String, name: String) -> Result<Shown, String>
```

## asset_remove

```rust
pub async fn asset_remove(id: String) -> Result<(), String>
```

Takes an asset off the shelf. Projects that use it keep their copy.
