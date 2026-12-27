# src-tauri/src/export/looks/ink/free/draw/plates.rs

What stands behind the letters: a plate behind all, each line, each word or the accent, a line under the accent, or an upright line beside all of it.

## beside

```rust
pub fn beside(size: f32, pad: f32) -> [f32; 2]
```

How far a line beside the words stands from them, and how wide it is, in the unit of `size`. `edit/ops/free.rs` uses it to leave room for the line at the edge of the picture.

## Group

```rust
struct Group { .. }
```

Letters that share one plate, and whether it follows their word, line or the whole text.

## Item::same

```rust
pub(super) fn same(&self, differs: impl Fn(usize, usize) -> bool) -> Vec<Range<usize>>
```

Splits the letters into stretches where neighbours do not differ.

## Item::groups

```rust
fn groups(&self) -> Vec<Group>
```

The groups for the kind of plate. Without any accent words, the accent plates go behind every line.

## Item::plates

```rust
pub(super) fn plates(&self, pen: &mut Pen, rest: &Rest, now: &Moment, ready: &[Ready])
```

Draws the plates. Each grows as its letters arrive and shrinks as they leave; line and accent plates wipe in from the side the text is read from.

## Item::under

```rust
fn under(&self, pen: &mut Pen, hang: &Solid, on: [f32; 4], size: f32, (e, alpha): (f32, f32), c: Rgb)
```

A line below the letters that is drawn from one end to the other and follows the path.

## Item::hang

```rust
fn hang(&self, rest: &Rest, now: &Moment, g: &Group) -> (Solid, f32)
```

The transform and opacity a plate takes from what it belongs to.
