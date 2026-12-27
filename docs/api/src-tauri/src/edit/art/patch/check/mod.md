# src-tauri/src/edit/art/patch/check/mod.rs

What is refused after a change, each with a message that names the place and says what may stand there. The AI reads these messages and puts its change right.

Refused: more than `MAX_ALL` parts, groups deeper than `MAX_DEEP`, more than `MAX_LISTS` tables, an unknown style, two parts with one id, an unknown colour, icon, table, part id or font, a formula that cannot be read, a path that cannot be read, a line with fewer than two points, a picture without an asset, a turned body with fewer than two points, a chart or a link in a stage, a movement or joint that a model does not have, and a chart without `chart`, table or focused row.

Whether an asset exists is not checked here (`ai/director/ops/build/drawn.md` does that).

## faulty

Messages for a drawing that cannot be read. See `faulty.md`.

## FONTS

The four fonts a part may name.

## deep

How many levels of parts there are.

## no_icon

The message for an unknown icon, with up to 8 names near to it.

## Sheet

The drawing and its ids, which the checks look things up in.

## Sheet::colour

Accepts an empty colour, `row` (the colour of the copy's row) and whatever `Art::tone` understands.

## Sheet::table

Accepts the name of a table, or an empty name when there is any table.

## Sheet::part

```rust
fn part(&self, p: &Part) -> Result<(), String>
```

Everything about one part.

## paper

The first part that cannot stand in a stage: a chart, a link or another stage. Only the parts of the stage are looked at, not what a drawing from the shelf holds.

## figure

```rust
fn figure(p: &Part) -> Result<(), String>
```

For a picture with `act` or `joints`: its asset must have a movement whose name holds `act`, and a part of each joint's name. An asset that does not exist passes.

## formulas

```rust
fn formulas(text: &str) -> impl Iterator<Item = &str>
```

The formulas between the braces of a text, without the digits after `:`. `{name}`, `{note}` and counting braces such as `{0>128}` are not formulas.

## check

```rust
pub fn check(art: &Art) -> Result<(), String>
```

The whole drawing. The first fault found is returned.
