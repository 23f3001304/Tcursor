# src-tauri/src/shoot/hand/mod.rs

How a calm, skilled hand moves. Nothing here is left to chance: the same step always gives the same movement.

## chance

```rust
pub fn chance(seed: &str, nth: u32) -> f32
```

A number from 0 to 1 that looks like chance, made out of a text and a number.

## between

```rust
pub fn between(seed: &str, nth: u32, from: f32, to: f32) -> f32
```

The same between two limits.
