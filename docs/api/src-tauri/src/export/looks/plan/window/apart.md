# src-tauri/src/export/looks/plan/window/apart.rs

Keeps risen parts of the window from covering each other.

## Card

```rust
struct Card { from: f32, to: P2, half: P2, up: f32 }
```

Where a part came from, where it goes, how large it is and how far up.

## card

```rust
fn card(t: &Told) -> Option<Card>
```

The card of a look. A hologram has a beam to the place it came from, so it stays where it is.

## way

```rust
fn way(a: Card, b: Card, first: bool) -> f32
```

How far `a` makes way for `b`: half of what is missing, to the side it came from, as far as both are up.

## apart

```rust
pub fn apart(told: &mut [Told], wide: f32)
```

Moves the cards that rise to one place next to each other, inside the window where they fit.

### Behaviours

`apart_tests.rs`.
