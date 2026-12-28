# src-tauri/src/objects/film/read.rs

Reads a shape film. The list of pictures is in memory, the pictures stay in the file until they are asked for.

## ShapeFilm

```rust
pub struct ShapeFilm { pub head: Head, file: File, boxes: bool, entries: Vec<Entry> }
```

## ShapeFilm::open

```rust
pub fn open(path: &Path) -> Option<ShapeFilm>
```

None when there is no such file, or it is not whole.

## ShapeFilm::nth

```rust
pub fn nth(&self, ms: u32) -> Option<usize>
```

Which picture is valid at this moment. None outside of the time the film covers.

## ShapeFilm::many

```rust
pub fn many(&self) -> usize
```

How many different pictures it has.

## ShapeFilm::picture

```rust
pub fn picture(&mut self, nth: usize) -> Option<Seen>
```

Unpacks one picture.
