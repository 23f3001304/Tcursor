# src-tauri/src/export/looks/ink/words/big/behind.rs

`behind-the-window`: a large word rises from behind the window. The window hides the lower fifth of the last line. Letters that need shaping only touch it, since the dots and marks below the line tell them apart. Drawn behind the window by the shader section `behind`.

## Stage

```rust
struct Stage {
    block: Block,
    // The middle of the block and the top of the window on the page.
    word: f32,
    top: f32,
    grow: f32,
    k: f32,
}
```

The word and the window as one group: the block, where it stands, the top of the window and how small the window gets.

## stage

```rust
fn stage(n: &Now) -> Stage
```

Lays the group out. Story and drawing both use it, so the word always meets the edge of the window, on a page of any shape and with one line or several.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The window gets smaller and moves to its place below the word.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The word, filled or as an outline. It sways, stands still, or runs past again and again, towards the right when it is read from the right.
