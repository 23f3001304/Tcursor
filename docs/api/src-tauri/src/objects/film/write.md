# src-tauri/src/objects/film/write.rs

Writes a shape film next to its place and puts it there when it is whole, so there is never half of one.

## Writer

```rust
pub struct Writer { file: BufWriter<File>, tmp: PathBuf, out: PathBuf, size: (u32, u32), from_ms: u32, entries: Vec<Entry>, last: Option<Seen>, at: u64, around: Option<[f32; 4]> }
```

## part

```rust
fn part(px: &[u8], (w, h): (u32, u32)) -> Option<[u16; 4]>
```

The smallest piece of a sheet that holds everything of the object.

## Writer::new

```rust
pub fn new(out: &Path, size: (u32, u32), from_ms: u32) -> Result<Writer>
```

Starts a film that covers the time from `from_ms` on.

## Writer::add

```rust
pub fn add(&mut self, ms: u32, seen: Seen) -> Result<()>
```

The next picture, valid from `ms` on. One that is the same as the last is not written.

## Writer::done

```rust
pub fn done(mut self, to_ms: u32) -> Result<Head>
```

Writes the list and puts the film in its place.

## Writer::drop_it

```rust
pub fn drop_it(self)
```

Throws away what was written so far.

## Writer::turn

```rust
pub fn turn(&mut self)
```

From here on the pictures go the other way in time.

## Writer::still

```rust
pub fn still(&mut self, ms: u32)
```

The picture that was written last is also right at this moment. Going back in time, it begins earlier than was known.
