# src-tauri/src/export/looks/story/depth/round.rs

Stories of shapes around the whole window: cloth, globe, floor, copies, curved screen and gallery.

## cloth

```rust
pub fn cloth(n: &Now) -> State
```

## globe

```rust
pub fn globe(n: &Now) -> State
```

Wraps the window into a ball that turns a whole number of times.

## wet_floor

```rust
pub fn wet_floor(n: &Now) -> State
```

The window stands on a mirroring floor. `a` is where the floor lies.

## echo

```rust
pub fn echo(n: &Now) -> State
```

Gives only the progress; the shape makes the copies.

## curved

```rust
pub fn curved(n: &Now) -> State
```

## gallery

```rust
pub fn gallery(n: &Now) -> State
```
