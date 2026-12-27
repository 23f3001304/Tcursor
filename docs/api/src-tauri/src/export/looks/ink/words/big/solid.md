# src-tauri/src/export/looks/ink/words/big/solid.rs

`thick-letters`: the sheet with the words is stacked in space by the shape `letters`, which makes them solid.

## tell

```rust
pub fn tell(n: &Now) -> State
```

How the solid letters stand: they sway, turn round once for about every five seconds of the block, or fall in.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, s: &State)
```

The words in the middle of the sheet. The shape gives them their depth and shadow, so there is none here.
