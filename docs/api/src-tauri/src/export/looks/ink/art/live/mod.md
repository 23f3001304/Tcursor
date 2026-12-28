# src-tauri/src/export/looks/ink/art/live/mod.rs

What a part knows about the moment it is drawn for: the time, how far it has come, which copy it is and its row. Formulas, keys and the colour `row` are worked out here.

## named

```rust
fn named(art: &Art) -> u64
```

A number for the names of the beats, by which read formulas are found again.

## OnWay

```rust
pub struct OnWay { pub round: f32, pub lit: f32, pub shade: f32 }
```

A part on its way from another one: how round its corners are by now, how much of its glow there is, and how dark its shadow is.

## Live

```rust
pub struct Live<'a> { pub art: &'a Art, pub t: f32, pub len: f32, pub p: f32, pub grown: f32, pub i: usize, pub n: usize, pub j: usize, pub chance: f32, pub row: Option<&'a Row>, pub bare: &'a str, pub most: f32, pub sum: f32, pub table: &'a [Row], pub beats: [f32; MAX_BEATS], pub which: u64, pub deep: u8, pub films: Films<'a>, pub aside: f32, pub midst: [f32; 2], pub on_way: Option<OnWay> }
```

`t` and `len` are seconds. `p` is how far the part has come in, `grown` how far its bars have risen and its numbers counted, both 0 to 1. `bare` is the colour of a row that has none. `deep` counts how many drawings this one lies in. `table` is the one that formulas read, `beats` are the numbers the drawing has named and `which` stands for their names. `films` are the pictures of the recording it can show. `aside` is how far this moment is from the middle of the frame, and `midst` are `p` and `grown` there. `on_way` is set for a part that is on its way from another one.

## Live::of

A drawing at a time, before any copy: all the way in, `i` 0 of 1. The beats are worked out here, again and again until those that build on others are right.

## Live::round

```rust
pub fn round(&self, p: &Part) -> f32
```

How round the corners of a part are, on its way too.

## Live::lit

```rust
pub fn lit(&self) -> f32
```

How much of a glow there is. All of it, unless the part is on its way.

## Live::at

```rust
pub fn at(&self, t: f32) -> Live<'a>
```

The same at another moment, with its beats.

## Live::reads

```rust
pub fn reads(&self, p: &Part) -> Live<'a>
```

The same for a part that names the table it reads.

## Live::over

```rust
pub fn over(&self, p: &Part, rows: &'a [Row]) -> Live<'a>
```

The same for copies that go through these rows: `most` and `sum` are those of the rows, and formulas read them when the part names no other table.

## Live::copy

```rust
pub fn copy(&self, i: usize, row: Option<&'a Row>, n: usize) -> Live<'a>
```

The same for copy `i` of `n`. `j` becomes the number of the copy around it. Without a row of its own it keeps the one of the copy around it. `r` follows from `i` and `j`, so it is the same in every frame.

## Live::usual

```rust
fn usual(&self) -> [f32; NAMES.len()]
```

What the names of a formula stand for at this moment, in the order of `NAMES`.

## Live::values

```rust
fn values(&self) -> (Values, usize)
```

The same with the beats behind them, and how many there are of all.

## Live::told

```rust
pub fn told(&self) -> Table<'a>
```

The rows and the size of the sheet, for the functions of a table.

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

`Art::tone`, plus the colour `row`: the tone of this copy's row, or `bare` when the row has none: what `many` says in `tone`, else `accent`. `row/0.4` is less of it.

## Live::ink

The red, green and blue of a colour, grey when it is unknown.

## Live::shade

```rust
pub fn shade(&self, p: &Part) -> f32
```

How dark the shadow of a part is. On its way from another one it goes from the shadow of that one to its own.
