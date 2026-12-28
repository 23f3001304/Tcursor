# src-tauri/src/export/looks/solid/draw/tile/light/floor.rs

The floor under the scene: only a shadow, or the floor and the wall of a studio.

## Floor

```rust
pub struct Floor {
    deep: P3,
    at: P3,
    up: P3,
    tone: [f32; 3],
    alpha: f32,
    cove: Option<P3>,
}
```

The floor under the scene, as the eye sees it.

## Floor::studio

```rust
pub fn studio(&self) -> bool
```

Whether it is the floor of a studio, which is seen everywhere.

## Floor::of

```rust
pub fn of(set: &Set) -> Option<Floor>
```

None when the scene has no floor or a see-through one, and for the mirror image.

## Floor::deep

```rust
pub fn deep(&self, m: [f32; 2]) -> f32
```

How deep it is at a spot of the picture.

## Floor::dark

```rust
pub fn dark(&self, set: &Set, dark: f32, m: [f32; 2]) -> [f32; 4]
```

The colour of a shadow that is so dark. In a studio the floor or the wall, that bright.

## Floor::bright

```rust
pub fn bright(&self, set: &Set, m: [f32; 2]) -> f32
```

How dark the floor is in a pixel, or in a studio how bright.

## Floor::point

```rust
pub fn point(&self, set: &Set, m: [f32; 2]) -> Option<Point>
```

Where the eye meets the floor at a pixel. None above the horizon.
