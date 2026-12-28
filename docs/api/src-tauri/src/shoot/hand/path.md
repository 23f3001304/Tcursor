# src-tauri/src/shoot/hand/path.rs

The way of the pointer.

## PER_SEC

```rust
const PER_SEC: f32 = 60.0;
```

Pictures in a second.

## secs

```rust
fn secs(far: f32, small: f32) -> f32
```

How long a way takes: longer when it is far and when the goal is small.

## along

```rust
fn along(u: f32) -> f32
```

How much of the way is done at a part of the time: quick at first, with a long soft landing.

## path

```rust
pub fn path(from: [f32; 2], to: [f32; 2], small: f32, seed: &str) -> Vec<[f32; 2]>
```

The pointer in every picture of a way: one gentle curve that ends exactly on the goal.

## land

```rust
pub fn land([x, y, w, h]: [f32; 4], seed: &str) -> [f32; 2]
```

Where the hand comes to rest on a thing: well inside, seldom in the exact middle.
