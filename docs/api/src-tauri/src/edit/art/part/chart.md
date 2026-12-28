# src-tauri/src/edit/art/part/chart.rs

What a chart part shows. Only the table and the choices are written down. Where every bar and label stands is worked out when it is drawn (`export/looks/ink/art/chart`).

## Chart

```rust
pub enum Chart { Bars, Columns, Lollipop, Funnel, Lines, Area, Race, Slope, Stacked, Donut, Strip, Waffle, People, Gauge, Dots, Heat }
```

Written in lower case. What each reads of a table:

- `bars`, `columns`, `lollipop`, `funnel`: the first number of every row.
- `lines`, `area`: one line for each row over its columns. A table with one number in each row is one line, and the rows are its periods.
- `race`, `slope`, `stacked`, `heat`: all columns. A race of one column is drawn as bars.
- `donut`, `strip`, `waffle`: the first number as a part of the whole.
- `people`, `gauge`: the first row only.
- `dots`: across, up and, as a third number, the size of the dot.

## Mark

```rust
pub struct Mark { pub value: f32, pub name: String }
```

A dashed line across the chart, such as an average or a goal. Bars, columns and lines draw it.

## Plot

```rust
pub struct Plot { pub kind: Chart, pub data: String, pub columns: Vec<String>, pub focus: Vec<String>, pub before: String, pub after: String, pub digits: Option<u8>, pub sort: bool, pub most: Option<f32>, pub least: Option<f32>, pub numbers: bool, pub names: bool, pub grid: bool, pub mark: Option<Mark>, pub thick: Option<f32> }
```

- `data`: the name of the table. Empty takes the first one.
- `columns`: the names of the table's columns: periods, parts of a stack, or the two axes of `dots`.
- `focus`: names of rows that the chart is about. They wear the accent and the others step back. Every name must be a row of the table.
- `before`, `after`: what stands around every number, such as a currency sign or ` min`.
- `digits`: digits after the point, at most 6 are used. Without it, as many as the numbers need, up to 2. When all numbers of the table are whole, none are written whatever it says.
- `sort`: the rows from the largest first number to the smallest.
- `most`, `least`: the ends of the scale. Which charts read them is in their pages.
- `numbers`, `names`: whether numbers and row names are written. Both are on by default.
- `grid`: fine lines behind the marks.
- `thick`: how much of its slot a bar takes, or the hole of a donut, 0 to 1.
