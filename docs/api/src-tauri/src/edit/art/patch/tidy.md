# src-tauri/src/edit/art/patch/tidy.rs

Brings what was read into its limits instead of refusing it: ids are given to parts without one, numbers are clamped to their ranges (`Part::numbers`), long words and lists are cut, and the values of `behind` are kept between 0 and 1. A side of the sheet that is not finite becomes 1000.

## MAX_TEXT

```rust
pub const MAX_TEXT: usize = 400;
```

The most characters of a part's `text`.

## MAX_POINTS

```rust
const MAX_POINTS: usize = 400;
```

## short

Cuts a string to so many characters.

## tidy_part

```rust
fn tidy_part(p: &mut Part, taken: &mut HashSet<String>)
```

One part and those inside of it. `taken` holds the ids in use, so a new id is not one of them.

## tidy

```rust
pub fn tidy(art: &mut Art)
```

The whole drawing.
