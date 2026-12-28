# src-tauri/src/objects/fetch/unzip.rs

Unpacks a zip with nothing but the code that is there already.

## number

```rust
fn number(b: &[u8], at: usize, len: usize) -> Option<u64>
```

A number out of a header.

## Entry

```rust
struct Entry { name: String, packed: bool, crc: u32, small: u64, whole: u64, at: u64 }
```

One file in the zip.

## entries

```rust
fn entries(file: &mut (impl Read + Seek)) -> Option<Vec<Entry>>
```

The list at the end of the zip.

## one

```rust
fn one(file: &mut (impl Read + Seek), e: &Entry, to: &Path) -> Option<()>
```

Unpacks one file and checks its sum.

## unzip

```rust
pub fn unzip(zip: &Path, to: &Path) -> Result<(), String>
```

Unpacks everything. A name that leads out of the folder, or sizes that are far too large, make it stop.
