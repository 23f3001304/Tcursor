# src-tauri/src/export/looks/ink/business/number/mod.rs

`big-number`: a figure counts up on a card next to the window. On a square page the card lies flat below the window, with the picture beside the number.

## Card

```rust
struct Card {
    size: P2,
    k: f32,
    flat: bool,
    column: f32,
    number: Block,
    label: Block,
}
```

The size of the card and the blocks on it. `k` scales the whole card to the page.

## typed

```rust
fn typed(n: &Now, run: f32) -> String
```

The number as it stands on the card at `run` (0 to 1) of its way, with its sign.

## share

```rust
fn share(n: &Now) -> f32
```

How full the ring is: 4.8 / 5 is almost full, and anything else is out of a hundred.

## card

```rust
fn card(n: &Now) -> Card
```

Lays the card out for this page.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The window goes to its place.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The card with its picture, the number and the words. The digits are in the atlas from the first frame on. The unit stands left of the number when it is read from the right.
