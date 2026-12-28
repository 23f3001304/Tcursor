# src-tauri/src/process/fetch.rs

Fetches a large file. What is there already counts, a broken connection is tried again, and nothing gets its name before size and SHA-256 are right.

## PROGRESS_EVERY

```rust
const PROGRESS_EVERY: u64
```

The bytes between two reports.

## READ_CHUNK

```rust
const READ_CHUNK: usize
```

The bytes read at once.

## CONNECT

```rust
const CONNECT: Duration
```

The longest wait for a connection.

## SILENCE

```rust
const SILENCE: Duration
```

The longest silence.

## TRIES

```rust
const TRIES: u32
```

How often in a row it may break without a new byte.

## LOOK_UP

```rust
const LOOK_UP: Duration
```

How often a pause looks whether it must end.

## STOPPED

```rust
pub const STOPPED: &str
```

The error of a stop.

## Want

```rust
pub struct Want<'a>
```

The address, the place, the size and the hash.

## Resume

```rust
pub enum Resume
```

What a half file is worth: all of it, its bytes, or nothing.

## resume_from

```rust
pub fn resume_from(part_len: u64, total: u64) -> Resume
```

Tells that from the two lengths.

## part_of

```rust
pub fn part_of(to: &Path) -> PathBuf
```

The name of the half file, with `.part` at the end.

## name_of

```rust
fn name_of(path: &Path) -> String
```

A file's name for an error.

## begun

```rust
fn begun(part: &Path, total: u64) -> std::io::Result<(File, u64, Sha256)>
```

Opens the half file and adds what is in it to the hash.

## Ended

```rust
enum Ended
```

How one connection ended.

## Going

```rust
struct Going<'a>
```

A file on its way.

## Going::again

```rust
fn again(&mut self) -> Result<(), String>
```

Begins from nothing.

## Going::once

```rust
fn once(&mut self, tell: &dyn Fn(u64, u64), stop: &dyn Fn() -> bool) -> Result<Ended, String>
```

One connection, from where it is to its end or its break.

## rest

```rust
fn rest(long: Duration, stop: &dyn Fn() -> bool) -> Result<(), String>
```

Waits, but ends when told to.

## fetch

```rust
pub fn fetch(want: &Want, tell: &dyn Fn(u64, u64), stop: &dyn Fn() -> bool) -> Result<(), String>
```

The whole way. The hash is taken while it comes in, so nothing is read twice.
