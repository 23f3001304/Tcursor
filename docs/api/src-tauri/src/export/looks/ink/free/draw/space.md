# src-tauri/src/export/looks/ink/free/draw/space.rs

Moves, turns and sizes in space, seen by an eye in front of the page. x goes right, y down and z towards the viewer.

## EYE

```rust
pub const EYE: f32 = 1150.0;
```

The distance of the eye from the page, in page units.

## NEAREST

```rust
const NEAREST: f32 = 0.06;
```

Things closer to the eye than this are not drawn.

## Solid

```rust
pub struct Solid(pub [[f32; 4]; 3]);
```

A 3 by 4 transform.

## STAYS

```rust
pub const STAYS: Solid = ..;
```

The transform that changes nothing.

## Solid::after

```rust
pub fn after(&self, n: &Solid) -> Solid
```

`n` first, then `self`.

## Solid::moved

```rust
pub fn moved(&self, x: f32, y: f32, z: f32) -> Solid
```

Adds a move.

## Solid::turned

```rust
pub fn turned(&self, a: f32) -> Solid
```

Adds a clockwise turn like a wheel, in degrees.

## Solid::flipped

```rust
pub fn flipped(&self, a: f32) -> Solid
```

Adds a turn that takes the top back, in degrees.

## Solid::spun

```rust
pub fn spun(&self, a: f32) -> Solid
```

Adds a turn that takes the right side back, in degrees.

## Solid::sized

```rust
pub fn sized(&self, x: f32, y: f32, z: f32, slant: f32) -> Solid
```

Adds a scale and a lean in degrees.

## Solid::faces

```rust
pub fn faces(&self) -> f32
```

How much the front looks at the viewer: 1 when flat, 0 from the side. Used to dim turned letters.

## Solid::z

```rust
pub fn z(&self) -> f32
```

How far forward its origin is.

## Solid::seen

```rust
pub fn seen(&self, [x, y]: [f32; 2], half: [f32; 2]) -> Option<Turn>
```

The flat perspective transform for a shape of half size `half`, with the eye looking at the page point `x`, `y`. `None` when any corner is too near or behind the eye.

## Frame

```rust
pub struct Frame {
    pub at: [f32; 2],
    pub turn: f32,
    pub half: [f32; 2],
}
```

A letter, word, line or text at rest: middle, turn in radians and half size.

## moved

```rust
pub fn moved(base: &Solid, f: &Frame, a: &At, em: f32, own: bool) -> Solid
```

Applies pose `a` to what rests in frame `f`, inside `base`; `em` is the unit of its distances. With `own` the result takes points from the frame's middle, else from page places.
