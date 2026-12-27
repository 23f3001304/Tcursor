# src-tauri/src/export/looks/story/depth/flat.rs

Stories that move the flat window or a part of it.

## tilt

```rust
pub fn tilt(n: &Now) -> State
```

Turns the window to one side with a light sheen across it.

## close_up

```rust
pub fn close_up(n: &Now) -> State
```

Lays the window back and brings the followed point close, with blur away from it.

## lift

```rust
pub fn lift(n: &Now) -> State
```

Raises one box out of the window and makes it larger, as far as the window has room.

## soft_focus

```rust
pub fn soft_focus(n: &Now) -> State
```

Keeps one box sharp and blurs the rest.

## vertigo

```rust
pub fn vertigo(n: &Now) -> State
```

The background moves away while the window grows a little.

## endless

```rust
pub fn endless(n: &Now) -> State
```

The picture holds itself again and again. `a` is how far the fall into it has gone.
