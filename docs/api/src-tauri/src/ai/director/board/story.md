# src-tauri/src/ai/director/board/story.rs

The story of a film in five lines, and what makes a sketch a list instead of a story.

## LONG

```rust
const LONG: usize = 200;
```

The most letters of one line.

## FIELDS

```rust
pub const FIELDS: [Field; 5]
```

The five lines as fields of the tool `storyboard`: `who`, `wants`, `but`, `turn` and `so`.

## Story

```rust
pub struct Story { pub who: String, pub wants: String, pub but: String, pub turn: String, pub so: String }
```

What happens in a film, before anybody has thought of a picture.

## Story::lines

```rust
pub fn lines(&self) -> [(&'static str, &str); 5]
```

The lines with their names, in the order in which they are told.

## Story::missing

```rust
pub fn missing(&self) -> Vec<String>
```

The names of the lines that are still empty.

## begins

```rust
fn begins(f: &Frame, with: &str) -> bool
```

Whether the reason of a frame begins with this word. Quotation marks and capitals do not matter.

## notes

```rust
pub fn notes(b: &Board, out: &mut Vec<String>)
```

Names the frames that follow without a "but" or a "so", and a film in which nothing ever gets in the way.
