# src-tauri/src/export/looks/solid/light/map/mod.rs

Soft shadows. The scene is looked at from each small lamp and from each way of the room. Every map keeps the depth and its square, so that a shadow gets wider the further away the thing is that throws it.

## Map

```rust
pub struct Map {
    axes: [P3; 3],
    from: [f32; 2],
    scale: f32,
    side: usize,
    first: f32,
    levels: Vec<Vec<[f32; 4]>>,
}
```

The scene as one far lamp sees it: how much of each spot is covered, how deep it lies there and that depth squared, with smaller copies for wide shadows. One empty spot goes around each copy.

## Caster

```rust
pub struct Caster<'a> {
    pub corners: Vec<P3>,
    pub mesh: &'a Mesh,
    pub alpha: f32,
    pub mirrored: bool,
}
```

A thing that can throw a shadow. A see-through one throws a weaker shadow.

Something that throws a shadow, with the places of its corners.

## Map::of

```rust
pub fn of(way: P3, side: usize, casters: &[Caster]) -> Map
```

`way` is where the light comes from.

## Map::seen

```rust
pub fn seen(&self, p: P3, n: P3, spread: f32) -> f32
```

How much of the lamp a point sees, from 0 to 1. `spread` is how wide the lamp is, as a share of its distance: far from what stands in the light the shadow gets that much wider.
