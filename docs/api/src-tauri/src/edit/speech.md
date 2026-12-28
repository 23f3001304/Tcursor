# src-tauri/src/edit/speech.rs

What somebody wants to hear said, and what was said for the film.

## SPEECH

```rust
pub const SPEECH: &str = "speech";
```

The `kind` of a sound that was said.

## MOST_LETTERS

```rust
pub const MOST_LETTERS: usize = 3_000;
```

The most letters of one piece.

## MOST_HOW

```rust
const MOST_HOW: usize = 200;
```

The most letters of how it is to be said.

## PACE

```rust
pub const PACE: (f32, f32) = (0.6, 1.6);
```

How much slower and faster than by itself a voice may speak.

## Say

```rust
pub struct Say {
    pub say: String,
    pub voice: String,
    pub how: String,
    pub pace: f32,
    pub language: String,
}
```

A request in plain data: the text, the name of a voice, how it is to be said, the pace, and the language. What is empty is as usual.

## plain

```rust
fn plain(text: &str) -> String
```

A text in one line, with single spaces.

## Say::checked

```rust
pub fn checked(self) -> Result<Self, String>
```

The request as it is worked on, with the pace in its limits, or a sentence that says why it is refused.

## Speech

```rust
pub struct Speech {
    pub of: Say,
    pub file: String,
    pub ms: u32,
    pub part: Option<[u32; 2]>,
    pub words: Vec<CaptionWord>,
    pub guessed: bool,
}
```

Something that was said: the request, the file in the project, how long it is, the part that is heard when an end was pulled in, and every word with its time in the file. `guessed` says that the times were worked out from the sound.

## plain_file

```rust
pub fn plain_file(name: &str) -> bool
```

Whether a file name is one plain name, so that a project from somewhere else cannot name a file outside.

## Speech::heard

```rust
pub fn heard(&self) -> [u32; 2]
```

The part of the file that is heard, in ms.

## Speech::long_ms

```rust
pub fn long_ms(&self) -> u32
```

How long that is.

## Speech::text

```rust
pub fn text(&self) -> String
```

The words that are heard, as one text.

## Speech::said

```rust
pub fn said(&self) -> impl Iterator<Item = CaptionWord> + '_
```

The words that are heard, counted from where the sound begins.
