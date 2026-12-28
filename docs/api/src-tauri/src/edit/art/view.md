# src-tauri/src/edit/art/view.rs

The camera of a drawing: a list of stops over its sheet (`Art::view`).

## Way

```rust
pub enum Way { Auto, Straight, Arc }
```

How the camera gets to a stop. `straight` keeps one point of the picture still while it comes closer. `arc` rises over what lies between and comes down again. `auto` takes the arc when the stop is more than a picture and a half away.

## Stop

```rust
pub struct Stop {
    pub at: When,
    pub secs: f32,
    pub to: String,
    pub on: Option<[f32; 4]>,
    pub room: Option<f32>,
    pub turn: f32,
    pub tip: f32,
    pub flip: f32,
    pub ease: Option<Ease>,
    pub way: Way,
    pub drift: f32,
}
```

It sets off at `at` and is there after `secs`; 0 is a cut. It looks at the part `to`, at the box `on` of the sheet, or at all of it. `room` is the share of the picture that stays free on each side: 0.12 around a part, nothing around a box. `turn`, `tip` and `flip` lean the sheet. Without `ease` it is quick to set off and slow to arrive. `drift` is how much closer it still gets every second, as a share. The first stop is where the camera is from the start. `at` may be a word of the narration.

## MAX_STOPS

```rust
pub const MAX_STOPS: usize = 60;
```

The most stops.

## LEAN

```rust
const LEAN: f32 = 80.0;
```

The most degrees a sheet leans.

## tidy

```rust
pub fn tidy(all: &mut Vec<Stop>)
```

Bounds the numbers and puts the stops in the order in which they come.
