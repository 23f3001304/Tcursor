# src-tauri/src/export/looks/story/point/boxed.rs

Pointing looks that work on a box or a spot.

## at_box

```rust
fn at_box(n: &Now, w: f32, h: f32, corner: f32) -> State
```

The box of the look, with a corner radius no larger than half its shorter side.

## magnifier

```rust
pub fn magnifier(n: &Now) -> State
```

A lens at the followed point that pops a little past its size.

## stage_light

```rust
pub fn stage_light(n: &Now) -> State
```

## neon

```rust
pub fn neon(n: &Now) -> State
```

## target

```rust
pub fn target(n: &Now) -> State
```

`a` is a short flash as the marks arrive.

## fire

```rust
pub fn fire(n: &Now) -> State
```

## x_ray

```rust
pub fn x_ray(n: &Now) -> State
```

## colour_pop

```rust
pub fn colour_pop(n: &Now) -> State
```
