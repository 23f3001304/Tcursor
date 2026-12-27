# src-tauri/src/export/looks/ink/business/cards/chapters.rs

`chapters`: a quiet bar for the whole video that shows which part is on and how far along it is. The parts are equally long.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The window gives the bar a little room. On an upright page there is enough already.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The bar with the names and a line for each part. The name of the part that is on is bold.

## fit

```rust
fn fit(names: &[&str], size: f32, wide: f32) -> f32
```

One size for all names. Long ones get smaller, but not too small: then they take more lines.
