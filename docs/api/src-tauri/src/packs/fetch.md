# src-tauri/src/packs/fetch.rs

Fetches models and the programs that run them, and takes them away again. Nothing here starts by itself.

## SPARE

```rust
const SPARE: u64
```

What must stay free on the disk.

## TELL_EVERY_MS

```rust
const TELL_EVERY_MS: u128
```

The shortest time between two reports.

## FROM

```rust
const FROM: &str
```

The note in an unpacked folder that says which zip it came from.

## STOPPED

```rust
pub const STOPPED: &str = "Stopped.";
```

The error that only says that somebody stopped it.

## there

```rust
pub fn there(folder: &Path, f: &File) -> bool
```

Whether a file is there: the right length, or for a zip the right note and the program it holds.

## whole

```rust
pub fn whole(pack: &Pack) -> u64
```

The size of a pack.

## name

```rust
fn name(folder: &Path, f: &File) -> PathBuf
```

Where a file is written first.

## part

```rust
fn part(folder: &Path, f: &File) -> u64
```

How much of a file is there that is not whole yet.

## begun

```rust
pub fn begun(folder: &Path, f: &File) -> bool
```

Whether some of a file is there.

## missing

```rust
pub fn missing(folder: &Path, pack: &Pack) -> u64
```

How much is still to be fetched. 0 means that all of it is there.

## size

```rust
pub fn size(bytes: u64) -> String
```

A size for people, such as "5.4 GB".

## room

```rust
fn room(folder: &Path, needs: u64, free: Option<u64>) -> Result<(), String>
```

`Err` when the disk is too full, with both numbers.

## unpacked

```rust
fn unpacked(folder: &Path, f: &File) -> Result<(), String>
```

Unpacks a zip beside its place and moves it there when it is whole.

## get

```rust
pub fn get(folder: &Path, pack: &Pack, have: &dyn Fn(u64), stop: &dyn Fn() -> bool) -> Result<(), String>
```

Fetches what is missing, one file after the other, and tells how many bytes are there. A stop keeps what is there, and the next time goes on from it.

## remove

```rust
pub fn remove(folder: &Path, pack: &Pack, keep: &dyn Fn(&File) -> bool) -> Result<(), String>
```

Takes away the files of a pack, also half ones, and nothing else. `keep` holds back a file that something else still needs.

## program

```rust
pub fn program(folder: &Path, zip: &str, name: &str) -> Option<PathBuf>
```

Finds a program in an unpacked folder.

## within

```rust
pub fn within(folder: &Path, name: &str) -> Option<PathBuf>
```

A program or a library, wherever it lies in a folder that came out of a zip.

## ends

```rust
fn ends() -> &'static str
```

What the name of a program ends with. Tests play the programs with small scripts, a trial on a bench (`settings/store.md`, `BENCH`) runs the real ones.
