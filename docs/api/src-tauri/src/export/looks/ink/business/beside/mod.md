# src-tauri/src/export/looks/ink/business/beside/mod.rs

The window makes room for something: beside it on a wide page, below it on all others. The stories and the drawings use the same numbers, so they always meet.

## Place

```rust
pub struct Place {
    pub page: P2,
    pub grow: f32,
    pub window: P2,
    // The free space that is left: left, top, right, bottom.
    pub free: [f32; 4],
    pub beside: bool,
}
```

How small the window gets, where its middle goes, and the space that is left, in page units.

## page

```rust
pub fn page(n: &Now) -> P2
```

The size of the page, worked out from `Now::room`. A story has no pen and no page.

## beside

```rust
pub fn beside(page: P2) -> bool
```

Whether the page is wide enough for two columns.

## place

```rust
pub fn place(n: &Now, right: bool, high: f32) -> Place
```

Lays window and free space out. `high` is how much height is wanted below the window.

## stand

```rust
pub fn stand(n: &Now, p: &Place, right: bool, e: f32) -> State
```

The window as a slab that goes to its place, `e` from 0 to 1. Beside words it turns a little towards them.
