# src-tauri/src/export/looks/core/formula/fun.rs

The functions of the formula language and their names.

## Fun

```rust
pub enum Fun { .. }
```

Every operator and function. `Add` to `More` are the signs `+ - * / < >` and unary minus; the rest are called by name.

## FUNS

```rust
pub const FUNS: [(&str, Fun, usize, usize); 46] = ..;
```

Name, function, and the fewest and most values it takes. Some have two names (`atan` and `atan2`, `mix` and `lerp`). `ease`, `spring`, `bounce`, `out`, `into` and `snap` go from 0 to 1 while their value goes from 0 to 1. `box` and `seg` give a distance that is negative inside, and `fill` turns a distance into cover. `one_of(i, a, b, ..)` picks from a list and begins again after its end, `shuffled(i, n)` gives every number below `n` a place of its own from 0 to 1 in a fixed chance order.

## PICTURE

```rust
pub const PICTURE: [(&str, Fun, usize, usize); 12] = ..;
```

The functions that read a picture at a place: `red`, `green`, `blue`, `lum`, `word` (how much of a letter is there) and `next` (brightness of the next clip). A third value averages over a circle of that size.

Four more ask how the letters lie around a place: `ink_edge(x, y, far)` is the distance to their edge, negative inside and at most `far`; `ink_soft(x, y, wide)` how much of them lies around it; `ink_most(x, y, ax, ay)` and `ink_mean(x, y, ax, ay)` the most and the average on the way to a second point. `letter_at(i, u, v)` and `word_hole(x, y)` look at the word of the effect (`made/letters.md`). Only `Formula::seeing` accepts them.

## DRAWING

```rust
pub const DRAWING: [(&str, Fun, usize, usize); 10] = ..;
```

The functions that only a formula of a drawing knows. Rows and columns count from 0, and the column may be left out for the first one. `val(row, column)` is a value, also between two of them; `flow` the same on a soft curve that never swings past a value. `upto(row)` adds up all rows before one, `row_at(amount)` is the row an amount falls into when all values lie end to end. `rank(row)` is its place when the largest is first, `ahead(row)` the sum of those before it in that order. `top` and `low` are the largest and smallest of a column. `late(way, place, spread)` lets many marks set off one after the other. `land(east, north)` is 1 on land.

## TABLE

```rust
pub const TABLE: [(&str, Fun); 6] = ..;
```

Words without brackets: `rows`, `cols`, `highest`, `lowest`, and `wide` and `high`, the size of the sheet.

## Fun::looks

```rust
pub fn looks(self) -> bool
```

Whether the function reads a picture or a table. Such a call is never worked out ahead of time.

### Functions for styles

`char_at` is a sign of the machine font by its number: the ten digits, then the 26 letters. It works on the processor too, the others only in a shader: `blue_noise` is a threshold without a pattern; `nearest_tone` finds the own colour that is nearest, or with a threshold one of the two that mix best; `tone_red`, `tone_green`, `tone_blue` give one of the own colours; `edge_way` and `edge_much` are the direction and the strength of the edges around a place; `sort_run` says how far along a direction the pixel lies that belongs here when runs between two brightnesses are sorted; `past_red` to `past_lum` read an earlier picture; `was_red` to `was_lum` the one before the first part of the effect.
