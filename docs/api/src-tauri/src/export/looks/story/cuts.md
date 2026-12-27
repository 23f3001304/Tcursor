# src-tauri/src/export/looks/story/cuts.rs

The stories of the change-overs.

## LOOKS

```rust
pub const LOOKS: &[Gear] = ..;
```

The gears of the change-overs, drawn by a shader or by a shape.

## plain

```rust
pub(super) fn plain(n: &Now) -> State
```

Progress `p` from the change-over clock, at an even speed.

## sideways

```rust
pub(super) fn sideways(n: &Now) -> State
```

`plain` with the direction setting as a mirror: the second choice is the other side, the fourth is upside down.

## whip

```rust
fn whip(n: &Now) -> State
```

A sharp slide. `a` is the eased position and `b` its speed, for the blur.

## portal

```rust
fn portal(n: &Now) -> State
```

A ring that opens, waits and then grows past the edges.
