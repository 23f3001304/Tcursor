# src-tauri/src/shelf/add/own.rs

What is done with the assets of one shelf.

## list

```rust
pub fn list(root: &Path) -> Vec<Asset>
```

Every asset in `root`, the newest first. Folders that are no asset are passed over.

## own

The folder of an id in this shelf, or a message that it is gone.

## rename

```rust
pub fn rename(root: &Path, id: &str, name: &str) -> Result<Asset, String>
```

A new name of at most 60 characters. The id stays.

## remove

```rust
pub fn remove(root: &Path, id: &str) -> Result<(), String>
```

Deletes the asset's folder.
