# src-tauri/src/edit/lost.rs

Remembers which projects had an `edit.json` that made no sense, so that the editor can say it once. `EditDoc::read` moves such a file aside and the project opens with new edits; before 2026-12-29 nothing told the user that their work was left out.

## LOST

```rust
static LOST: Mutex<Option<HashSet<PathBuf>>>
```

The `edit.json` paths that were moved aside since the program started and that nobody was told about yet.

## lost

```rust
fn lost() -> MutexGuard<'static, Option<HashSet<PathBuf>>>
```

The list, also after a panic elsewhere left the lock poisoned.

## note

```rust
pub fn note(edit: &Path)
```

Called by `EditDoc::read` after `preserve_corrupt`. It does not matter who read the file first (the editor, the export, the AI): the note waits for the editor.

## take

```rust
pub fn take(edit: &Path) -> bool
```

Whether the edits at this path were lost, once. The second call says `false`.
