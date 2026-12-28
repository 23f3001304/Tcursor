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

## Fun::looks

```rust
pub fn looks(self) -> bool
```

Whether the function reads a picture. Such a call is never worked out ahead of time.
