# src-tauri/src/export/looks/plan/mod.rs

Turns the live looks of one output frame into an ordered list of drawing steps with their shader numbers.

## spoken

The spoken words of a block. See `spoken.md`.

## Plan

```rust
pub struct Plan { pub steps: Vec<Step>, pub window: bool, pub hand: bool, pub seas: Vec<Box<U>>, pub stills: Vec<u32>, pub face: bool, pub cut: Option<u32> }
```

`window` says the window is needed as its own picture, also for a drawing that shows it, `face` that a drawing shows the webcam, `hand` that the steps paint the pointer so it must not be drawn again, `cut` where the live change-over starts. `seas` are the moving seas, each drawn over the one before. `stills` is one list for all looks; each finds its own by `Told::stills`.

## STILLS

```rust
const STILLS: usize = 16;
```

The most stills in that list.

## plan

```rust
pub fn plan(m: &Moment, looks: &[Look], before: bool) -> Option<Plan>
```

The steps for one frame, or `None` when no look is on. `before` asks for the picture a change-over leaves: the looks on the window and the background, without the change. A hidden screen drops the looks that work on the window. The order of the steps is in `window/order.rs`.

## geo

```rust
fn geo(m: &Moment, told: &[Told]) -> Geo
```

Where window, zoom and pointer are now and, for a motion blur, a shutter's length ago.

## one_shutter

```rust
fn one_shutter(told: &mut Vec<Told>)
```

Keeps the strongest of several motion blurs. A camera has one shutter.

## follow

```rust
fn follow(told: &mut [Told], win: P2)
```

Gathers the clicks around the middle while the window has flown away, as far as it has. A click shape inside another shape keeps its clicks, since it still plays on the flat window.

## stills

```rust
fn stills(told: &mut [Told]) -> Vec<u32>
```

Puts the stills of all looks into one list, and the moments that drawings show. Looks with the same ones share them, and a look that no longer fits uses the first ones.
