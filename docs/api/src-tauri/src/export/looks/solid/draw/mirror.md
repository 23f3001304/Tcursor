# src-tauri/src/export/looks/solid/draw/mirror.rs

What a satin floor shows of the things on it. The scene is drawn once more as if the eye were below the floor, with a fourth of the pixels in each direction, with the shadows it already has. The higher a thing is above the floor, the softer and fainter it gets.

## Mirror

```rust
pub struct Mirror {
    level: Level,
    pub much: f32,
}
```

The things as the floor shows them, and how clearly.

## Mirror::of

```rust
pub fn of(set: &Set) -> Option<Mirror>
```

None without a floor that mirrors.

## Mirror::seen

```rust
pub fn seen(&self, [x, y]: [f32; 2], facing: f32) -> ([f32; 4], f32)
```

What the floor shows in the pixel around a spot, as light with its opacity, and how much of that is seen: more the flatter one looks at the floor.
