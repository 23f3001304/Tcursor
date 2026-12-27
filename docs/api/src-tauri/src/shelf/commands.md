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

## asset_add

```rust
pub async fn asset_add(path: String) -> Result<Shown, String>
```

Puts a file on the shelf (`add/mod.md`).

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
