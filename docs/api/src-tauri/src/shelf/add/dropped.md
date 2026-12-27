# src-tauri/src/shelf/add/dropped.rs

Files that were dropped onto the window. The webview knows their names and their bytes, not their paths. So they are written into a folder of their own first, and put on the shelf when all of them are there.

## MOST_FILES

```rust
const MOST_FILES: usize = 64;
```

The most files of one drop.

## room

```rust
pub fn room(batch: &str) -> Result<PathBuf, String>
```

Where the files of one drop wait. `batch` is letters and digits only, so it never leads out of the temporary folder.

## lay

```rust
pub fn lay(dir: &Path, nth: usize, bytes: &[u8]) -> Result<(), String>
```

Writes one file under its number.

## ending

The lower case ending of a name.

## Taken

```rust
pub struct Taken { pub assets: Vec<Asset>, pub missed: Option<String> }
```

What came onto the shelf, and why the last one that was left out did not work.

## take

```rust
pub fn take(root: &Path, dir: &Path, names: &[String]) -> Taken
```

Gives the waiting files their names back and adds them, models first. What a model brought along (its colours and textures) does not become an asset of its own, and neither does a file of an unknown kind that came with a model. The folder is removed. INVARIANT: a name with a folder in it is left out.
