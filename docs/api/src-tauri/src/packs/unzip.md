# src-tauri/src/make/fetch/unzip.rs

A small reader of zips, for the three that are fetched.

## DIRECTORY

```rust
const DIRECTORY: &[u8]
```

The mark of the end of the list.

## ENTRY

```rust
const ENTRY: &[u8]
```

The mark of an entry in the list.

## LOCAL

```rust
const LOCAL: &[u8]
```

The mark before a file.

## TAIL

```rust
const TAIL: u64
```

Where the end of the list can be.

## MOST_FILES

```rust
const MOST_FILES: usize
```

The most files.

## MOST_BYTES

```rust
const MOST_BYTES: u64
```

The most bytes when unpacked.

## BROKEN

```rust
const BROKEN: &str
```

The error.

## number

```rust
fn number(b: &[u8], at: usize, len: usize) -> Option<u64>
```

A number of 2 or 4 bytes.

## Entry

```rust
struct Entry
```

One file in the list.

## entries

```rust
fn entries(file: &mut (impl Read + Seek)) -> Option<Vec<Entry>>
```

The list, or `None` when it is damaged or too large.

## one

```rust
fn one(file: &mut (impl Read + Seek), e: &Entry, to: &Path) -> Option<()>
```

Unpacks one file and checks its sum.

## unzip

```rust
pub fn unzip(zip: &Path, to: &Path) -> Result<(), String>
```

Unpacks all of it into a folder. A name that leads out of the folder ends it.
