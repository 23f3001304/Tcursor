# src-tauri/src/export/looks/story/depth/shapes.rs

Stories that cut the window into parts or blocks.

## PARTS

```rust
const PARTS: [[f32; 5]; 7] = ..;
```

Guessed parts of a window for when the user marked none: each a box as a share of the window and how high it rises.

## cards

```rust
fn cards(n: &Now) -> Vec<Card>
```

The whole window first, then up to seven parts: the user's, or the guessed ones. A marked part inside another rises higher.

## standing

```rust
fn standing(n: &Now, e: f32, lie: Pose, up: Pose) -> Option<Pose>
```

The lying or the upright pose, as the setting says, reached by `e`.

## layers

```rust
pub fn layers(n: &Now) -> State
```

The parts rise one after the other.

## pop_up

```rust
pub fn pop_up(n: &Now) -> State
```

The parts unfold like a book. `up` is here an opening angle from `OPEN`, not a height.

## skyline

```rust
pub fn skyline(n: &Now) -> State
```

## unfold

```rust
pub fn unfold(n: &Now) -> State
```

## glass

```rust
pub fn glass(n: &Now) -> State
```

## assemble

```rust
pub fn assemble(n: &Now) -> State
```

## apart

```rust
pub fn apart(n: &Now) -> State
```

The window comes apart and turns a whole number of times.
