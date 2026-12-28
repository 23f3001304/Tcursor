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
pub struct Shades { pub tones: Vec<String>, pub turn: f32 }
```

1 to 4 colours along the direction `turn`, in degrees: 0 leads to the right, 90 down, which is the default.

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
pub struct Many { pub n: u32, pub data: String, pub lay: Lay, pub gap: f32, pub across: u32, pub far: f32 }
```

- `n`: how many copies, 1 to 400, default 3.
- `data`: a table. When it has rows there is one copy for each row, and `n` is not used.
- `gap`: the room between neighbours, default 24.
- `across`: how many stand next to each other in a grid, 1 to 100, default 4.
- `far`: the radius of a ring.

## MAX_COPIES

```rust
pub const MAX_COPIES: u32 = 400;
```

The most copies of `n`.
