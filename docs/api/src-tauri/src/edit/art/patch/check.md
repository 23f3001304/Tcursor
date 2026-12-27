# src-tauri/src/edit/art/patch/check.rs

What is refused after a change, each with a message that names the place and says what may stand there. The AI reads these messages and puts its change right.

Refused: more than `MAX_ALL` parts, groups deeper than `MAX_DEEP`, more than `MAX_LISTS` tables, an unknown style, two parts with one id, an unknown colour, icon, table, part id or font, a formula that cannot be read, a path that cannot be read, a line with fewer than two points, a picture without an asset, and a chart without `chart`, table or focused row.

Whether an asset exists is not checked here (`ai/director/ops/build/drawn.md` does that).

## FONTS

The four fonts a part may name.

## faulty

```rust
pub fn faulty(all: &Value, e: serde_json::Error) -> String
```

Makes a message out of a drawing that could not be read: it names the first part and key, or the first row, that cannot be read, and else gives the reader's own message.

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
