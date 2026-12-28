# src-tauri/src/ai/director/board/notes.rs

What is weak about a sketch, before anybody has drawn a film from it.

## FIRST_S

```rust
const FIRST_S: f32 = 1.5;
```

The second by which the first main frame stands.

## LONGEST_S

```rust
const LONGEST_S: f32 = 5.0;
```

The longest time between two main frames.

## MOST_WORDS

```rust
const MOST_WORDS: usize = 9;
```

The most words of one frame.

## LARGE

```rust
const LARGE: f32 = 0.6;
```

How much of the sheet's width or height the largest thing should fill.

## SAME

```rust
const SAME: f32 = 0.6;
```

How much two boxes share to count as the same place.

## NEAR_MIDDLE

```rust
const NEAR_MIDDLE: f32 = 0.09;
```

How near to the middle counts as the middle.

## seen

```rust
fn seen(t: &Thing, sheet: [f32; 2]) -> [f32; 4]
```

The part of a thing that lies on the sheet, from 0 to 1.

## size

```rust
fn size(b: [f32; 4]) -> f32
```

How much of the sheet a box covers.

## largest

```rust
fn largest(f: &Frame, sheet: [f32; 2], letters: bool) -> Option<[f32; 4]>
```

The largest thing, or the largest letters. A ground that fills everything does not count.

## alike

```rust
fn alike(a: Option<[f32; 4]>, b: Option<[f32; 4]>) -> bool
```

Whether two boxes are nearly the same one.

## names

```rust
fn names<'a>(all: impl Iterator<Item = &'a Frame>) -> Vec<&'a str>
```

The ids of frames.

## joins

```rust
fn joins(b: &Board, out: &mut Vec<String>)
```

From one frame to the next: nothing goes over, nothing says how, the layout is the same, or too long nothing new.

## shares

```rust
fn shares(b: &Board, out: &mut Vec<String>)
```

What too many frames have in common: only letters, one plane, the main thing in the middle, a camera that stands still, plain shapes.

## notes

```rust
pub fn notes(b: &Board) -> Vec<String>
```

All weak places, in the order of the film first.
