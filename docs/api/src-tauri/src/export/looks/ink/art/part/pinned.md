# src-tauri/src/export/looks/ink/art/part/pinned.rs

What lies flat on the sheet but holds on to a spot in a stage.

## plate

```rust
pub fn plate(pen: &mut Pen, p: &Part, l: &Live)
```

The ground behind the words of a label, as large as they are. `round` of the part is how round its corners are.

## pinned

```rust
pub fn pinned<'a>(
    pen: &mut Pen,
    p: &'a Part,
    pin: &Pin,
    l: &Live<'a>,
    over: Over<'a>,
    held: &HashMap<&str, Held>,
) -> bool
```

Moves the pen so that the part counts from its spot, and draws the line and the dot. With a `thick` of 0 there is neither. A label directly on the sheet stays where one can see it, also when the sheet is larger than the page. The line grows as the label comes, and all of it fades when the spot gets hidden or leaves the page. Says whether anything can be seen.
