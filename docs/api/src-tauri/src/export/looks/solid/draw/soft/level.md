# src-tauri/src/export/looks/solid/draw/soft/level.rs

A layer in smaller and smaller sizes.

## Tone

```rust
pub type Tone = [f32; 5];
```

A colour that is linear and holds its opacity already, that opacity, and the one of the whole scene there.

## Level

```rust
pub struct Level {
    pub size: [usize; 2],
    pub tones: Vec<Tone>,
    pub soft: Vec<f32>,
}
```

One size of a layer: its colours, and how soft it is there.

## Level::tone

```rust
pub fn tone(&self, x: f32, y: f32) -> (Tone, f32)
```

The colour and the softness between the places.

## Level::half

```rust
pub fn half(&self) -> Level
```

Half as large, each place the middle of four.

## Level::filled

```rust
pub fn filled(&mut self, seen: Vec<f32>)
```

`seen` is how much of each place shows something whose softness is known. Elsewhere the layer gets as soft as what lies around.
