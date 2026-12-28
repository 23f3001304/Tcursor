# src-tauri/src/export/looks/solid/draw/soft/level.rs

A layer in smaller and smaller sizes.

## Level

```rust
pub struct Level {
    pub size: [usize; 2],
    pub tones: Vec<[f32; 4]>,
    pub soft: Vec<f32>,
}
```

One size of a layer: colours that are linear and hold their opacity already, and how soft it is there.

## Level::tone

```rust
pub fn tone(&self, x: f32, y: f32) -> ([f32; 4], f32)
```

The colour and the softness between the places.

## Level::half

```rust
pub fn half(&self) -> Level
```

Half as large, each place the middle of four.

## Level::filled

```rust
pub fn filled(&mut self)
```

Where nothing is seen a layer gets as soft as what lies around.
