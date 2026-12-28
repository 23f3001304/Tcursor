# src-tauri/src/ai/director/library/dress.rs

Letters that keep their room when the words or the font change, and what a treatment does to a drawing.

## WIDE

How wide a line runs in each font, next to the same line in `rounded`. Measured on headlines.

## SAME

How wide a font runs that is not in the list.

## wide

```rust
pub fn wide(art: &Value) -> f64
```

How wide the letters of a drawing run: by its own `font`, or by the one of its `style`.

## smaller

Makes the letters of one part smaller. Its `size` can be a number, a formula, or assignments with a formula at the end.

## fitted

```rust
pub fn fitted(art: &mut Value, was: f64, now: f64)
```

Makes all letters of a drawing smaller when the new font runs wider, so that no line leaves its place. Narrower letters stay as they are, and so does a part with its own font.

## said

```rust
pub fn said(head: &mut Value, text: &str)
```

Puts other words into a headline. A longer text gets smaller letters: in a headline that breaks its lines at `w` by the area it takes and by its longest word, otherwise by its length.

## each_part

Goes through all parts, also in groups and in drawings within the drawing.

## veiled

```rust
fn veiled(p: &Value, t: &Entry) -> Option<Value>
```

The group that lies over one picture: the parts of `veil`, cut at the box of the picture and coming in together with it. Only pictures with `clip` get one, because a cut-out thing has no box to be seen.

## photos

Does to every picture what the treatment says, and lays the veil over it.

## dressed

```rust
pub fn dressed(art: &mut Value, t: &Entry)
```

A treatment over a whole drawing: its colours and font, then its pictures, then the parts under and over all of it.
