# src-tauri/src/export/looks/ink/words/loose/wave.rs

`wave`: the letters ride on a wave that never ends.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Every letter goes up and down a little after the one before it, and leans with the wave. The lines stand further apart when the wave is high. Letters that hang together ride it as one.

### Behaviors

- `joined_letters_ride_the_wave_as_one`
