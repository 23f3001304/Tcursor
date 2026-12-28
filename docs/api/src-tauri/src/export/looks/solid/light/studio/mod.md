# src-tauri/src/export/looks/solid/light/studio/mod.rs

The studio around the scene: a soft lamp, a bright room and strips of light, all as sums and not as a picture, so that metal and lacquer have something to mirror that never flickers. With a `cove` the lamp hangs close by and the room is darker (`cove.md`).

## LAMPS

```rust
pub const LAMPS: usize = 8;
```

The lamp is a round field of small ones, and the room is seen in that many ways.

## WAYS

```rust
pub const WAYS: usize = 16;
```

In how many ways the room is seen.

## Sight

```rust
pub type Sight = [f32; LAMPS + WAYS];
```

How much of each lamp and of the room in each way a point sees.

## Studio

```rust
pub struct Studio {
    pub up: P3,
    pub lamps: [P3; LAMPS],
    pub ways: [P3; WAYS],
    pub key: P3,
    pub fill: P3,
    pub rim: f32,
    pub behind: [P3; 2],
    sky: [P3; 3],
    lamp: Panel,
    panels: Vec<Panel>,
    spread: f32,
    shade: f32,
    shadows: Shadows,
    pub close: bool,
    floor: f32,
    pub zoom: f32,
}
```

The light of a scene, with all its shadow maps.

## Studio::of

```rust
pub fn of(scene: &Scene, v: &View, seen: &[Seen]) -> Studio
```

Sets up the light and looks at the scene from every lamp.

## Studio::shares

```rust
pub fn shares(&mut self, o: &Studio, back: [Place; 2])
```

Takes over the shadows of the same room, seen in another way. `back` leads from there to here. The mirror image in the floor uses this.

## Studio::sight

```rust
pub fn sight(&self, p: P3, n: P3) -> Sight
```

What the point `p` with the normal `n` sees of each lamp and of the room.

## Studio::room

```rust
pub fn room(&self, n: P3) -> P3
```

The light of the whole room on a matt surface that looks towards `n`.

## Studio::mirrored

```rust
pub fn mirrored(&self, r: P3, rough: f32) -> [P3; 2]
```

What is mirrored in way `r`: the lamp, and everything else.
