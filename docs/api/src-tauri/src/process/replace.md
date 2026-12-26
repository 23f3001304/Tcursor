# src-tauri/src/process/replace.rs

One file, replaced whole or not at all.

## replace

```rust
pub fn replace(path: &Path, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()>
```

`write` fills a temporary sibling (`proc::tmp_sibling`). That file is forced to the disk and then renamed over `path`. A crash or a power cut in the middle leaves the old file or the new one, never half of one. When anything fails, the sibling is removed and the old file stays.

### Used by

- `src-tauri/src/session/record/keep/files.rs` - every file a running take saves.
- `src-tauri/src/events/track/cursorlayer.rs` - `layer.json`.

### Behaviors

- `a_write_that_fails_leaves_the_old_file_and_nothing_else`
