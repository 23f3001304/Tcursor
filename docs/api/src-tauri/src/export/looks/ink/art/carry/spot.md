# src-tauri/src/export/looks/ink/art/carry/spot.rs

How one place on the page turns into another one. A place is kept as a box in the units of its part and as the way these lie on the page, so it can be turned, sized and leaning.

## Spot

```rust
pub struct Spot { pub on: Turn, pub frame: Frame, pub round: f32, pub alpha: f32, pub tall: f32, pub shade: f32 }
```

Where a part is on the page: its box in its own units, how these lie on the page, the round of its corners, how much of it is seen, how high a line of its letters is, and how dark its shadow is.

## Flat

```rust
struct Flat { mid: [f32; 2], size: [f32; 2], turn: f32, lean: Turn }
```

The same as a box on the page. `lean` is what a middle, a size and a turn cannot say, and nothing for a part that lies flat.

## sized

```rust
fn sized([x, y]: [f32; 2]) -> Turn
```

A change of size as a `Turn`.

## moved

```rust
fn moved([x, y]: [f32; 2]) -> Turn
```

A shift as a `Turn`.

## stood

```rust
fn stood(mid: [f32; 2], turn: f32) -> Turn
```

A shift to `mid` after a turn.

## Flat::between

```rust
fn between(&self, to: &Flat, k: f32) -> Flat
```

The box a part `k` of the way to another one. It turns the shorter way around.

## Spot::within

```rust
pub fn within(self, by: f32) -> Spot
```

The same a little smaller all around, by so many units of the page.

## Spot::mid

```rust
fn mid(&self) -> [f32; 2]
```

The middle of its box in its own units.

## Spot::flat

```rust
fn flat(&self) -> Flat
```

Its box on the page. Its sizes are measured through the middle, which a lean leaves alone.

## Spot::unit

```rust
fn unit(&self, f: &Flat) -> [f32; 2]
```

How many units of the page one of its own is, across and down.

## Spot::looks

```rust
fn looks(&self, f: &Flat, letters: bool) -> f32
```

How large it looks: the height of its letters, or the side of a square as large as its box.

## Spot::rounded

```rust
fn rounded(&self, f: &Flat) -> f32
```

How round its corners are on the page.

## on_way

```rust
pub fn on_way(own: &Spot, (a, b): (&Spot, &Spot), k: f32, stretches: bool) -> Spot
```

Where something that stands at `own` is drawn a part `k` of the way from `a` to `b`, one of which it is itself. At its own end it is drawn exactly as without a journey. What stretches takes the size and the corners between the two; everything else keeps its proportions and grows evenly, by its letters when both have some.

## Spot::part

```rust
pub fn part(self, [x, y, w, h]: [f32; 4]) -> Spot
```

A part of it, said in shares of its box: where an object is in the window.

## change

```rust
pub fn change(both: bool, far: f32) -> [f32; 2]
```

How much of the new part and of the old one is there on the way. When `both` can stretch, the new one is there at once and the old one fades on top of it, so nothing shines through; of anything else one goes while the other one comes.
