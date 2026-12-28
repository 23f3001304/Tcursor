# src-tauri/src/make/voice/keep.rs

Everything that was ever said, under a name made of what was asked for, so nothing is made or paid for twice. What a project uses is copied into it.

## MADE_BY

```rust
const MADE_BY: u32 = 1;
```

Goes up when what is kept means something else.

## Told

```rust
pub enum Told {
    Voice,
    Heard,
    Sound,
}
```

How it is known when each word is said: from the voice, from speech recognition, or from the sound alone.

## Piece

```rust
pub struct Piece {
    pub ms: u32,
    pub told: Told,
    pub words: Vec<CaptionWord>,
}
```

A sentence as it was said.

## Kept

```rust
pub struct Kept(pub PathBuf);
```

The folder.

## name

```rust
pub fn name(of: &[&str]) -> String
```

The name of a request.

## Kept::sound

```rust
pub fn sound(&self, name: &str) -> PathBuf
```

The file of a sentence.

## Kept::about

```rust
fn about(&self, name: &str) -> PathBuf
```

The file with its words.

## Kept::get

```rust
pub fn get(&self, name: &str) -> Option<Piece>
```

A sentence, if both files are there.

## Kept::put

```rust
pub fn put(&self, name: &str, piece: &Piece) -> Result<(), String>
```

Keeps the words of a sentence. It counts as there from then on, so the sound is written first.

## homes

```rust
fn homes() -> Vec<PathBuf>
```

Where the files of the user lie.

## find

```rust
pub fn find(project: &Path, file: &str) -> Option<PathBuf>
```

A file of a project: in the project, or still only with the user.

## bring

```rust
pub fn bring<'a>(project: &Path, files: impl Iterator<Item = &'a str>)
```

Copies what a project says into it, so that it can be moved and sent as one.
