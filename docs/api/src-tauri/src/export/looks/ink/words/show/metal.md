# src-tauri/src/export/looks/ink/words/show/metal.rs

`metal`: gold, silver, sunrise or pearl.

## METALS

```rust
const METALS: [[Rgb; 5]; 4] = ..;
```

Five colours for each metal: dark, middle, bright, ground and edge.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

A sky above, a hard horizon and a ground below in every line; that is what makes it look like metal. A bright rim catches the light and a shine runs across. Emoji keep their colours and only get the rim and the shine.
