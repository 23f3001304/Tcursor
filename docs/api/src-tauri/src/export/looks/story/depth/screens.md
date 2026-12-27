# src-tauri/src/export/looks/story/depth/screens.rs

Stories that show several screens in space. They travel on `steady` or `moves`, so they never jump when a block is stretched or short.

## cube

```rust
pub fn cube(n: &Now) -> State
```

Turns a box a whole number of times.

## carousel

```rust
pub fn carousel(n: &Now) -> State
```

Steps around a ring of five screens. The steps are a multiple of five, so it ends on the window itself.

## tunnel

```rust
pub fn tunnel(n: &Now) -> State
```

`a` is the distance still to fly, which runs down to zero.

## spiral

```rust
pub fn spiral(n: &Now) -> State
```

## stack

```rust
pub fn stack(n: &Now) -> State
```

A deck of screens that moves one step at a time.
