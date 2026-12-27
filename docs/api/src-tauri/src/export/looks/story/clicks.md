# src-tauri/src/export/looks/story/clicks.rs

The stories of the click looks. Most have an empty story: their shader reads the clicks itself.

## LOOKS

```rust
pub const LOOKS: &[Gear] = ..;
```

The gears of the click looks. Several also scatter sprites.

## click

```rust
const fn click(key: &'static str) -> Gear
```

A gear with an empty story and a shader of the same name.

## push

```rust
fn push(n: &Now) -> State
```

The window swings back from each click like on springs, away from where it was pressed.

## blocks

```rust
fn blocks(n: &Now) -> State
```

Leans the window back only when the lying-down setting is chosen.
