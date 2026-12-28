# src-tauri/src/export/looks/ink/art/part/moved.rs

What coming in and leaving do to a part at one moment.

## EYE

```rust
const EYE: f32 = 1900.0;
```

The least distance of the eye from the page, in its units, for tipping and flipping.

## FAR

```rust
const FAR: f32 = 60.0;
```

How far a part travels when `Move.far` is not set.

## Moved

```rust
pub struct Moved {
    come: (How, f32, f32),
    go: (How, f32, f32),
    pub p: f32,
    pub even: f32,
    pub cut: bool,
}
```

For each way: what it is, how far it is (1 is all there) and how far it travels. `p` is how far the part has come in, `even` the same without the curve. `cut` is true while a part whose way is `none` with an `at` is not there yet, or is gone already.

## Moved::of

The state of a part's ways at this moment, with its delays.

## Moved::leaves

```rust
pub fn leaves(&self) -> f32
```

How much of it has not left yet.

## Moved::led

```rust
pub fn led(&mut self)
```

Takes `carry` out: somebody else moves the part from place to place.

## Moved::there

```rust
pub fn there(&self) -> f32
```

How much of its way in and out a part has made, 0 to 1.

## Moved::drawn

How much of its lines a `draw` way leaves drawn, 1 without one.

## Moved::typed

```rust
pub fn typed(&self) -> f32
```

How much of a text is typed, 1 without a `type` way.

## Moved::blur

```rust
pub fn blur(&self) -> f32
```

How blurred a text still is by a `soft` way, from 1 to 0.

## Moved::blurs

```rust
pub fn blurs(&self) -> bool
```

Whether it ever is blurred.

## Moved::slides

```rust
pub fn slides(&self) -> bool
```

Whether it slides behind an edge now, which must lie where the words really are.

## Moved::opened

```rust
pub fn opened(&self) -> f32
```

How visible a chart is that comes by `draw`: it grows by itself, so all of it is there after a sixth of the time, however long the growing takes.

## Moved::apply

```rust
pub fn apply(&self, pen: &mut Pen, at: Frame, mid: [f32; 2])
```

Moves, fades or clips the pen. Leaving runs the movement the other way, so a part that came up leaves upward. `carry` without a place to go on from fades.

## pen_size

The eye distance for a part of this box.

## leaned

```rust
pub fn leaned(tip: f32, flip: f32, eye: f32) -> Turn
```

A lean over the top and around the side, in degrees, with perspective.

## Moved::body

```rust
pub fn body(&self, [_, _, _, h]: Frame) -> (Place, f32)
```

The same ways for a body in a room: where it stands around its own middle, with y up, and how much of it is there. `spin` turns around the upright axis, and `wipe` only fades.
