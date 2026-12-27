# src-tauri/src/export/looks/ink/art/chart/kit.rs

What every chart shares: its rows, colours, letters, labels, bars and the marked line.

## SERIES

```rust
const SERIES: [&str; 5] = ["accent", "second", "third", "fourth", "rest"];
```

The colours of several things in one chart, in this order. Everything after the fifth is `rest`.

## SPREAD

```rust
const SPREAD: f32 = 0.6;
```

How much later than the first one the last mark sets off, as a share of the growing.

## GAP

```rust
pub const GAP: f32 = 3.0;
```

The room between two fields that touch.

## Sheet

```rust
pub struct Sheet<'a> { pub l: &'a Live<'a>, pub plot: &'a Plot, pub rows: Vec<&'a Row>, pub at: Frame, pub size: f32, pub ink: Rgb, pub quiet: Rgb, pub hair: Rgb, pub digits: usize, pub font: &'a str }
```

One chart at one moment. `size` is the letter size of its labels.

## Label

```rust
pub struct Label<'a> { pub text: Cow<'a, str>, pub at: P2, pub side: Side, pub size: f32, pub tone: Rgb, pub alpha: f32, pub weight: u16, pub wide: Option<f32> }
```

Words of a chart. `at` is the left, middle or right of them and the middle of their height.

## needed

The digits after the point that a number needs: 0 from 1000 on, else 0, 1 or 2.

## step

```rust
pub fn step(far: f32, about: f32) -> f32
```

A round step of a scale, 1, 2, 2.5, 5 or 10 times a power of ten, so that `far` has about `about` steps.

## RUNGS

```rust
const RUNGS: usize = 24;
```

The most lines a scale ever has.

## rungs

```rust
pub fn rungs(lo: f32, hi: f32, by: f32) -> impl Iterator<Item = f32>
```

The numbers of a scale: the multiples of `by` from `lo` to `hi`. *Why they are counted and not added up:* at a billion, adding a small step changes nothing, and a loop that waits for the end would never finish.

## above

```rust
pub fn above(lo: f32, hi: f32) -> f32
```

The upper end of a scale. It is always so far above the lower one that numbers of this size can lie between them.

## Sheet::of

```rust
pub fn of(p: &'a Part, plot: &'a Plot, l: &'a Live<'a>, at: Frame) -> Sheet<'a>
```

Reads the table and sorts it when asked. The letter size is the part's `size`, else one that fits the box, from 16 to 44.

## Sheet::say

A number as the chart writes it, with `before` and `after`.

## Sheet::grown

```rust
pub fn grown(&self, i: usize, n: usize) -> f32
```

How far mark `i` of `n` has grown, 0 to 1. The first ones set off first.

## Sheet::most

The end of the scale: `plot.most`, else the largest first number or the marked value.

## Sheet::is_focus

Whether the chart is about this row.

## Sheet::focused

Whether it is about any row.

## Sheet::tone

The colour of a row among rows of one kind: its own tone, else `accent`, and `rest` when the chart is about other rows.

## Sheet::series

The colour of a column or row that is something of its own.

## Sheet::own

The colour of row `i` when rows are different things: `series` unless the row has a tone or the chart has a focus.

## Sheet::word

The colour of a row's words: quiet for rows the chart is not about.

## Sheet::label

A label with the usual size, colour and weight.

## Sheet::put

Writes a label. With `wide` it keeps inside that width.

## Sheet::wide

How wide a text is.

## Sheet::names

The room the longest row name needs, at most `most` of the box width. 0 without names.

## Sheet::bar

```rust
pub fn bar(&self, pen: &mut Pen, on: [f32; 4], side: usize, c: Paint)
```

A bar that is square where it stands and a little round at its far end. `side` says which way it grows: 0 right, 1 down, 2 left, 3 up.

## Sheet::hairline

A fine line for grids and axes. It fades in early.

## Sheet::mark

The dashed line of `plot.mark` with its name and value. It draws in the second half of the growing.

## Sheet::upon

The colour of words that lie on a field of a colour.
