# src-tauri/src/export/looks/solid/light/shadows.rs

The scene as every lamp sees it.

## Shadows

```rust
pub struct Shadows {
    pub maps: Arc<Vec<Map>>,
    back: Option<[Place; 2]>,
}
```

One map for each lamp and each way into the room.

## Shadows::close

```rust
pub fn close(&self, p: P3) -> f32
```

How close above a point of the floor things stand, 1 where they touch it. Only a studio has the map for this.

## Shadows::of

```rust
pub fn of(scene: &Scene, v: &View, seen: &[Seen], ways: &[P3]) -> Shadows
```

The maps of a scene. When the lamps stand in the room and do not go along with the eye, the maps are kept as long as nothing moves, so an eye that goes around does not pay for them again.

## Shadows::seen_by

```rust
pub fn seen_by(&self, first: [Place; 2]) -> Shadows
```

The same shadows for points that `first` has to lead back to where they are.

## Shadows::on

```rust
pub fn on(&self, p: P3, n: P3) -> [P3; 2]
```

A point and the way it looks, as the lamps see them.
