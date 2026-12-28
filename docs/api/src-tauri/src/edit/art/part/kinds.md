# src-tauri/src/edit/art/part/kinds.rs

The small types of a part. All are written in lower case in JSON.

## Kind

```rust
pub enum Kind {
    Group,
    Box,
    Oval,
    Line,
    Path,
    Link,
    Words,
    Icon,
    Picture,
    Graphic,
    Chart,
    Stage,
    Solid,
    Paper,
}
```

`Group` is the default. `Line` is straight pieces through `points` or one line that follows its `curve`, `Path` any SVG outline, and `Link` a line from one part to another that follows both. `Graphic` is a whole drawing of its own in the box of the part. `Stage` is a room with things in it that are seen by a camera, its parts are bodies (`stage.md`). `Solid` is a body that no flat part stands for, by its `shape`. `Paper` is a ground of dots or lines without an end.

## Paper

```rust
pub enum Paper {
    Dots,
    Grid,
    Lines,
    Crosses,
}
```

What repeats on patterned paper, once in every `size` units. `Dots` is the default. The numbers of the variants are those `ink.wgsl` counts by.

## Fill

```rust
pub enum Fill { One(String), Many(Shades) }
```

One colour, or a run of colours. In JSON a string or `{"tones": [..], "turn": 90}`.

## Shades

```rust
pub struct Shades { pub tones: Vec<String>, pub turn: f32, pub at: Option<Num> }
```

1 to 4 colours along the direction `turn`, in degrees: 0 leads to the right, 90 down, which is the default. With `at` it is one colour, picked from them by a number from 0 to 1, so that a colour can follow a value or change over time.

## Tip

```rust
pub enum Tip { None, Arrow, Dot }
```

What stands at an end of a line.

## Way

```rust
pub enum Way { Straight, Curve, Corner }
```

The shape of a link.

## Lay

```rust
pub enum Lay { Across, Down, Grid, Ring, Still }
```

Where copies stand. `Still` puts them all in one place, for formulas that use `i`.

## Many

```rust
pub struct Many { pub n: u32, pub data: String, pub units: f32, pub tone: String, pub lay: Lay, pub gap: f32, pub across: u32, pub far: f32 }
```

- `n`: how many copies, 1 to `MAX_COPIES`, default 3.
- `data`: a table. When it has rows there is one copy for each row, and `n` is not used.
- `units`: a row has a copy for every so many of its value, so that 12 stands there as twelve. The copies know their row, and `row_at(i * units)` says which one it is.
- `tone`: the colour that `row` stands for where a row has none of its own. Without it that is `accent`.
- `gap`: the room between neighbours, default 24.
- `across`: how many stand next to each other in a grid, 1 to 100, default 4.
- `far`: the radius of a ring.

## MAX_COPIES

```rust
pub const MAX_COPIES: u32 = 2400;
```

The most copies.

## Many::each

```rust
pub fn each(&self, row: &Row) -> usize
```

How many copies a row has.

## Many::count

```rust
pub fn count(&self, rows: &[Row]) -> usize
```

How many there are of all rows, or `n` without rows.
