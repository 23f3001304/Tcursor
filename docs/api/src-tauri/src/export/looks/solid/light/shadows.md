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

## Shadows::of

```rust
pub fn of(scene: &Scene, v: &View, seen: &[Seen], ways: &[P3]) -> Shadows
```

The maps of a scene. When the lamps stand in the room and do not go along with the eye, the maps are kept as long as nothing moves, so an eye that goes around does not pay for them again.

## Shadows::on

```rust
pub fn on(&self, p: P3, n: P3) -> [P3; 2]
```

A point and the way it looks, as the lamps see them.
