# src-tauri/src/export/looks/solid/shapes/kept.rs

Shapes are remembered by the numbers they were made from, so that a film does not make them again for each frame.

## kept

```rust
pub fn kept(kind: u32, numbers: &[f32], make: impl FnOnce() -> Mesh) -> Arc<Mesh>
```

A shape that was made from the same numbers before is not made again. The shapes that nobody asked for the longest go first when there are too many.

### Behaviors

- `a_shape_with_the_same_numbers_is_not_made_again`

## sound

```rust
pub fn sound(v: f32) -> f32
```

A size that can be drawn: never below nothing, never without end.

### Behaviors

- `numbers_that_make_no_sense_still_give_a_sound_shape`
