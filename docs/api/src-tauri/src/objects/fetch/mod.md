# src-tauri/src/objects/fetch/mod.rs

Fetches the models after the user has said yes to their size, checks them and unpacks them.

## there

```rust
fn there(folder: &Path, f: &File) -> bool
```

Whether a file is there. For a zip the library that is needed has to be there too: a virus scanner may have taken it away.

## whole

```rust
pub fn whole(pack: &Pack) -> u64
```

How many bytes all files have together.

## name

```rust
fn name(folder: &Path, f: &File) -> PathBuf
```

Where a file is written to. A zip is only there until it is unpacked.

## missing

```rust
pub fn missing(folder: &Path, pack: &Pack) -> u64
```

How many bytes are still to be fetched. Half a file counts as half.

## size

```rust
pub fn size(bytes: u64) -> String
```

A number of bytes in words.

## unpacked

```rust
fn unpacked(folder: &Path, f: &File) -> Result<(), String>
```

Unpacks a zip next to its place and moves it there when it is whole.

## get

```rust
pub fn get(folder: &Path, pack: &Pack, w: &Watch) -> Result<(), String>
```

Fetches what is missing, one file after the other. A stop keeps what is there.

## within

```rust
pub fn within(folder: &Path, name: &str) -> Option<PathBuf>
```

Finds a file that came in a zip, wherever it lies in there.
