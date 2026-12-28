# src-tauri/src/export/looks/ink/art/cam/mod.rs

The camera that flies over the sheet of a drawing.

## ROOM

```rust
const ROOM: f32 = 0.12;
```

The share of the picture that stays free on each side of a part it looks at.

## Cam

```rust
pub struct Cam { shot: Shot, page: f32 }
```

The camera at one moment.

## glide

```rust
fn glide(p: f32) -> f32
```

The usual pace of a flight: quick to set off and slow to arrive.

## measured

```rust
fn measured(p: &Part, l: &Live, at: Frame) -> Frame
```

The real box of words without a width. `places.md` only guesses it.

## aimed

```rust
fn aimed(s: &Stop, l: &Live, places: &Places, page: [f32; 2]) -> Shot
```

What a stop looks at right now, with its drift.

## Cam::of

```rust
pub fn of(l: &Live, places: &Places, page: [f32; 2]) -> Option<Cam>
```

Where the camera is. `None` for a drawing without stops. A stop that sets off while the camera still flies takes over from there without a jerk.

## Cam::on

```rust
pub fn on(&self, z: f32) -> Option<(Turn, f32)>
```

How something that far above the sheet lies on the page, whose middle is at 0, 0, and how much of it is there. It fades before it reaches the camera.
