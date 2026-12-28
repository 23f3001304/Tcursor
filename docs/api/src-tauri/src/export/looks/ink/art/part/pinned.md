# src-tauri/src/export/looks/ink/art/part/pinned.rs

What lies flat on the sheet but holds on to a spot in a stage.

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

Moves the pen so that the part counts from its spot, and draws the line and the dot. A label directly on the sheet stays inside of it. The line grows as the label comes, and all of it fades when the spot gets hidden. Says whether anything can be seen.
