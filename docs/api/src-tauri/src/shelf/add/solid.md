# src-tauri/src/shelf/add/solid.rs

Puts a 3D file on the shelf.

## LARGE

The side of `picture.png`, the portrait.

## SMALL

The side of the thumbnail.

## MOST_NAMES

The most part names that are written down.

## Whole

```rust
pub struct Whole { figure: Figure, beside: Vec<(String, Vec<u8>)> }
```

A 3D file as it was read, with the files it names.

## Whole::read

```rust
pub fn read(src: &Path, bytes: &[u8]) -> Result<Whole, String>
```

Reads the file and everything it names from the folder it lies in. A file that is not in the folder the model says is looked for right beside it: whoever drops the files loses their folders.

## Whole::names

```rust
pub fn names(&self) -> Vec<String>
```

The names of the files beside it, without folders.

## Whole::number

```rust
pub fn number(&self, own: u32) -> u32
```

The number for the id, made from `own` (that of the main file) and all files beside it. So the same body with a changed colour file is another asset. Without files beside it, it is `own`.

## solid

```rust
pub fn solid(dir: &Path, src: &Path, bytes: &[u8], whole: Whole, a: &mut Asset) -> Result<(), String>
```

Copies the file into `model/` as `model.<ending>`, with every file it names, so the asset stays whole when the user moves their own files. It writes the names of its parts and movements, and its size as thousandths of its fitted width and height. INVARIANT: only names that the reader let through get here, and none of them leads out of the folder.
