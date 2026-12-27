# src-tauri/src/export/looks/ink/business/cards/name_plate.rs

`name-plate`: who is speaking, and what they do. An empty line is left out and leaves no hole.

## Plate

```rust
struct Plate<'a> {
    now: &'a Now<'a>,
    k: f32,
    // The edge of the page that it stands at, and its foot.
    edge: f32,
    foot: f32,
    right: bool,
    tone: Rgb,
}
```

The place and the size of the plate, shared by its three styles.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Draws the chosen style in the left or the right corner.

## blocks

```rust
fn blocks(pen: &mut Pen, p: &Plate)
```

Two bars that slide out of the edge, one after the other.

## card

```rust
fn card(pen: &mut Pen, p: &Plate)
```

A white card with the first letters of the name in a circle. Two Arabic letters there do not join.

## bare

```rust
fn bare(pen: &mut Pen, p: &Plate)
```

Only the words, on a picture that gets darker towards the bottom.
