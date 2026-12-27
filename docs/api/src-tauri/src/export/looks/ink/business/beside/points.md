# src-tauri/src/export/looks/ink/business/beside/points.rs

`key-points`: a heading and up to three points beside the window.

## Points

```rust
struct Points {
    head: Block,
    list: Vec<Block>,
    k: f32,
    wide: f32,
    high: f32,
}
```

The heading and the points in their final size.

## points

```rust
fn points(n: &Now, [w, h]: P2, start: f32) -> Points
```

Sets them as large as the space allows. All points have one size.

## fitted

```rust
fn fitted(n: &Now) -> Points
```

The same for this page.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The window goes to its place.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

The heading, then the points one by one, each with its tick. Empty points are left out. When the heading is read from the right, the ticks stand at the right.
