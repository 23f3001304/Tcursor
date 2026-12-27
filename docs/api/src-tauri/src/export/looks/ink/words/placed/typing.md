# src-tauri/src/export/looks/ink/words/placed/typing.rs

`typing`: words are typed, on the picture, in a search bar or in a terminal.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The words that have been typed so far and the caret behind the last one: at its left when it is read from the right. The box has its full size from the start.

## bar

```rust
fn bar(pen: &mut Pen, b: &Block, high: f32, [mx, y]: [f32; 2]) -> (f32, f32)
```

The search bar. The magnifying glass stands where the words begin, at the right for Arabic. Gives back where the words begin.

## screen

```rust
fn screen(pen: &mut Pen, b: &Block, high: f32, [mx, y]: [f32; 2], tone: Rgb) -> (f32, f32)
```

The terminal. Gives back where the words begin.
