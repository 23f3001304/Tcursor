# src-tauri/src/shoot/film/roll.rs

Pictures on their way into a film, through ffmpeg.

## FPS

```rust
pub const FPS: u64 = 60;
```

Pictures in a second.

## QUALITY

```rust
const QUALITY: u8 = 17;
```

How fine the film is. Smaller is finer.

## COLOURS

```rust
const COLOURS: &str;
```

How the colours of the browser's pictures become those of a film.

## Roll

```rust
pub struct Roll { child: Child, last: Vec<u8>, pub frames: u64 }
```

The running ffmpeg and the last picture.

## Roll::start

```rust
pub fn start(out: &Path, size: (u32, u32)) -> Result<Self, String>
```

Opens a film of a size.

## Roll::push

```rust
pub fn push(&mut self, picture: Option<Vec<u8>>) -> Result<(), String>
```

The next picture, or the last one again.

## Roll::end

```rust
pub fn end(mut self) -> Result<u64, String>
```

Closes the film and says how many pictures it has.

## Roll::drop

```rust
fn drop(&mut self)
```

Ends ffmpeg when the film was given up.
