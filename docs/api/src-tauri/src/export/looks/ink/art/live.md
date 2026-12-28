# src-tauri/src/export/looks/ink/art/live.rs

What a part knows about the moment it is drawn for: the time, how far it has come, which copy it is and its row. Formulas, keys and the colour `row` are worked out here.

## Live

```rust
pub struct Live<'a> { pub art: &'a Art, pub t: f32, pub len: f32, pub p: f32, pub grown: f32, pub i: usize, pub n: usize, pub j: usize, pub chance: f32, pub row: Option<&'a Row>, pub most: f32, pub sum: f32, pub deep: u8, pub films: Films<'a>, pub aside: f32 }
```

`t` and `len` are seconds. `p` is how far the part has come in, `grown` how far its bars have risen and its numbers counted, both 0 to 1. `deep` counts how many drawings this one lies in. `films` are the pictures of the recording it can show. `aside` is how far this moment is from the middle of the frame.

## led

```rust
fn led(keys: &[Key], t: f32, len: f32) -> f32
```

The value of keys at a time. Before the first key its value holds, after the last its value. A key earlier than the one before it counts as at the same time.

## Live::of

A drawing at a time, before any copy: all the way in, `i` 0 of 1.

## Live::copy

```rust
pub fn copy(&self, i: usize, rows: &'a [Row], n: usize) -> Live<'a>
```

The same for copy `i` of `n`. `j` becomes the number of the copy around it. With rows, `row`, `most` and `sum` are those of the table. Without rows they stay as they were. `r` follows from `i` and `j`, so it is the same in every frame.

## Live::values

```rust
pub fn values(&self) -> [f32; NAMES.len()]
```

What the names of a formula stand for at this moment, in the order of `NAMES`.

## Live::still

```rust
pub fn still(&self) -> Live<'a>
```

The middle of the frame, for pictures that are slow to draw and must not be drawn twice.

## Live::say

```rust
pub fn say(&self, formula: &str) -> f32
```

A formula for this moment. One that cannot be read gives 0. The values are in the order of `NAMES` (`edit/art/num.md`), and `grow` is `grown` eased out.

## Live::num

A `Num` for this moment.

## Live::along

```rust
pub fn along(&self, n: &Num, u: f32) -> f32
```

The same at a place along a line or a text, from 0 to 1, which its formula knows as `u`.

## Live::or

A `Num` that may be missing, with the usual value.

## Live::asset

```rust
pub fn asset<'b>(&'b self, p: &'b Part) -> &'b str
```

The picture of a part. `row` stands for the one that this copy's row of the table names.

## Live::tone

```rust
pub fn tone(&self, said: &str) -> Option<Tone>
```

`Art::tone`, plus the colour `row`: the tone of this copy's row, `accent` when the row has none. `row/0.4` is less of it.

## Live::ink

The red, green and blue of a colour, grey when it is unknown.

## usual

The curve of a way in that names none: even for a fade, smooth for drawing, wiping and soft, a small overshoot for a pop, out for the rest.

## coming

```rust
pub fn coming(m: &Move, t: f32, late: f32) -> (f32, f32)
```

How far a part is in at `t`, with and without the curve. `late` is added to `at`.

## leaving

```rust
pub fn leaving(m: &Move, left: f32, late: f32) -> f32
```

1 while it is all there, 0 when it is gone. `left` is the time until the end. A curve that swings past its end is replaced by a plain one.
