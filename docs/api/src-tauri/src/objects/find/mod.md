# src-tauri/src/objects/find/mod.rs

Finds the shape of an object in every picture of its time, once, and writes it down.

## Span

```rust
struct Span { from: u64, at: u64, to: u64 }
```

Which pictures are looked at: from the one it was found in to the last, and from there back to the first.

## Span::of

```rust
fn of(o: &Object, all_ms: u32) -> Span
```

The pictures for the times of an object.

## Span::part

```rust
fn part(&self, seen: u64) -> f32
```

How much is done after so many pictures.

## both

```rust
fn both(roll: &Roll, span: &Span, w: &Watch, out: &mut Writer, mut step: impl FnMut(&[u8], bool) -> Result<Seen>) -> Result<()>
```

Goes both ways through the recording. Pictures that are the same as the one before are not looked at again.

## boxed

```rust
fn boxed(roll: &Roll, span: &Span, w: &Watch, rect: [f32; 4], out: &mut Writer) -> Result<()>
```

Follows a card or a button without a model.

## plain

```rust
fn plain(v: u8) -> u8
```

Fewer steps of grey. They pack much better, and nobody sees the difference.

## drawn

```rust
fn drawn(roll: &Roll, span: &Span, w: &Watch, eyes: &mut dyn Eyes, out: &mut Writer) -> Result<()>
```

Asks the model for each picture, brings its mask to the edges of the picture, and keeps the edge still.

## find

```rust
pub fn find(paths: &ProjectPaths, o: &Object, w: &Watch, eyes: impl FnOnce(Ask) -> Result<Box<dyn Eyes>, String>) -> Result<PathBuf, String>
```

Finds an object and keeps its shape in the project. `eyes` starts the model and is not called for a box. When it is stopped, nothing is left behind.
