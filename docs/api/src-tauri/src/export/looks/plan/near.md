# src-tauri/src/export/looks/plan/near.rs

The neighbours of a drawing on the timeline: which one it goes on from, and which one goes on from it.

## before

```rust
pub fn before<'a>(looks: &'a [Look], look: &Look) -> Option<Near<'a>>
```

The drawing that ends where this one begins and has a part that this one takes over. Of several it is the one in the same row.

## next

```rust
pub fn next<'a>(looks: &'a [Look], look: &Look) -> Option<&'a Art>
```

The drawing that goes on with parts of this one.

## both

```rust
fn both<'a>(look: &'a Look, before: Option<Near<'a>>) -> impl Iterator<Item = &'a Art>
```

The drawing and the one it goes on from, for as long as both are drawn.

## cuts

```rust
pub fn cuts(look: &Look, before: Option<Near>) -> Vec<(Film, String)>
```

The objects both cut out of the recording, each once.

## films

```rust
pub fn films(look: &Look, before: Option<Near>) -> (Vec<Film>, Vec<u32>)
```

What of the recording a drawing shows and the moments among it, together with those of the drawing it goes on from.
