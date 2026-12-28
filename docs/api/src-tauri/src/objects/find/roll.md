# src-tauri/src/objects/find/roll.rs

The pictures of a recording in the order they are shown, on the same grid as the export, forwards and backwards.

## Look

```rust
pub enum Look { Grey, Colour, Sharp }
```

How a picture is wanted: grey and in full size, in colour for a model, or in colour and finer.

## Roll

```rust
pub struct Roll { film: PathBuf, begins_ms: u64, crop: Option<(u32, u32)>, pub size: (u32, u32), look: Look, pub all_ms: u32 }
```

An open recording, of the screen or of the webcam.

## nth_at

```rust
pub fn nth_at(ms: u32) -> u64
```

The picture that is on show at a moment.

## first_ms

```rust
pub fn first_ms(nth: u64) -> u32
```

The first moment a picture is on show at.

## at_most

```rust
fn at_most((w, h): (u32, u32), long: u32) -> (u32, u32)
```

A size with the same shape and even sides that is no longer than `long`.

## Roll::open

```rust
pub fn open(paths: &ProjectPaths, o: &Object, look: Look) -> Result<Roll>
```

Reads where the recording begins and how long it is.

## Roll::bytes

```rust
pub fn bytes(&self) -> usize
```

The size of one picture.

## Roll::run

```rust
pub fn run(&self, from: u64, to: u64, see: &mut dyn FnMut(u64, &[u8]) -> Result<bool>) -> Result<()>
```

Shows the pictures from one to another, for as long as `see` wants more.

## Roll::back

```rust
pub fn back(&self, from: u64, to: u64, see: &mut dyn FnMut(u64, &[u8]) -> Result<bool>) -> Result<()>
```

The same backwards, in short pieces that are kept in memory while they are shown.
