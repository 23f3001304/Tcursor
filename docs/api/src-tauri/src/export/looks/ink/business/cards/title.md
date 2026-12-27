# src-tauri/src/export/looks/ink/business/cards/title.rs

`title`: an opening title. The recording waits behind it, then comes forward.

## BIG

```rust
pub const BIG: Style = plain(780, -0.03, 1.06);
```

The letters of a title.

## LINE

```rust
pub const LINE: Style = plain(480, -0.012, 1.26);
```

The line below it.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The picture is soft and dark until the title leaves.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Title and line as one group in the middle of the height, centred or at the left, on the picture or on a page in full colour. At the left, words that are read from the right end on one line at their right.
