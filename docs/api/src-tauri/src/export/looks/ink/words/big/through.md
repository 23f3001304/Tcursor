# src-tauri/src/export/looks/ink/words/big/through.rs

`through-the-letters`: the next clip shows inside of the letters, then we fly through the widest place of one of them.

## tell

```rust
pub fn tell(n: &Now) -> State
```

How far the change-over has come.

## hole

```rust
fn hole(b: &Block) -> [f32; 3]
```

The widest place in the ink of a letter near the middle: x, y and the room around it.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, st: &State)
```

White letters: the shader section `letters-cut` shows the next clip where the sheet is filled. The words grow around the hole until it covers the whole page, whatever its shape. The last frame fills the page. An emoji is a hole in its own shape.
