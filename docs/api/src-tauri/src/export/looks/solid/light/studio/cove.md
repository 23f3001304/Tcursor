# src-tauri/src/export/looks/solid/light/studio/cove.rs

What is only there where the lamp hangs close by, in a room with a floor and a wall. Everywhere else each of these gives what changes nothing.

## Studio::wide

```rust
pub fn wide(&self, p: P3) -> P3
```

A length in the room. Where the eye sees more than the room is wide, the room grows with that, so a wide world does not get dark at its sides.

## Studio::high

```rust
pub fn high(&self, p: P3) -> f32
```

How high above the floor a point is, in units of the scene.

## Studio::falls_off

```rust
pub fn falls_off(&self, p: P3) -> f32
```

How much brighter or darker a point is than the middle, by how far away the lamp is from it.

## Studio::near

```rust
pub fn near(&self, p: P3) -> f32
```

How close above a point of the floor things stand, 1 where they touch it.

## Studio::from_there

```rust
pub fn from_there(&self, p: P3, r: P3) -> P3
```

Which way one sees in a mirror at a point. What is mirrored there hangs close by, so on a flat surface it is not the same everywhere.

## Studio::stands

```rust
pub fn stands(&self, p: P3, n: P3) -> f32
```

How much of the light of the room reaches a point that looks towards `n`: little right above the floor.

## Studio::below

```rust
pub fn below(&self, p: P3, r: P3) -> f32
```

How bright the floor is that is seen in way `r` in a mirror at `p`: dark close to where the mirror stands.

## missing

```rust
pub fn missing(s: &Studio, sight: &Sight, up: P3) -> f32
```

How much of the light that a floor would get does not reach it. The lamp counts in full. The room counts mostly from above, and faintly where only little of it is hidden.

## floor

```rust
pub fn floor(s: &Studio, sight: &Sight, p: P3, up: P3) -> f32
```

How bright the floor of a studio is, 1 where the lamp shines on it freely in the middle of the picture.
