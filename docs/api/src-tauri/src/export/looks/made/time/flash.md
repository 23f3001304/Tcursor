# src-tauri/src/export/looks/made/time/flash.rs

Keeps the film safe for people who are sensitive to light. The rule is the one of the web guidelines: never more than three flashes within a second. Every effect that flashes says so in its `flash` formula. The guard works out that formula for the whole film, takes all effects together, and holds back every flash after the third within a second. Saturated red is only allowed half the brightness.

The guard only knows what a formula says. That the drawn pictures keep to the rule too is measured in `export/gpu/engine/ready_tests.rs` for every ready-made change-over, with the sliders where they begin and at their end: those with a `flash` again and again without a pause, the others once. So several of the others right after each other, such as `exposure`, can still be more than three. What it cannot know is how light the recording is: the few other moments that `burst` shows may differ a lot, but there are never more than five of them.

## MOST

The most flashes within a second: 3.

## Guard

```rust
pub struct Guard(Vec<Held>)
```

The stretches of the film in which a flash is held back, and how bright it may be there.

## is_red

```rust
fn is_red(tone: &str) -> bool
```

Whether a colour is saturated red, in linear light: four fifths of its light is red.

## Flashing

One effect with a flash, its formula already read, and the span of the film it covers.

## Flashing::wants

```rust
fn wants(&self, ms: u32, wide: f32) -> f32
```

How bright the effect wants its flash at a moment of the film, before the rule. 0 outside of its block.

## Flashing::shows

```rust
fn shows(&self, ms: u32, wide: f32) -> f32
```

The same as it is seen. A change-over shows the clips alone in its first and its last picture, so two of them right after each other are two flashes, even if each one is bright all the way.

## Guard::of

```rust
pub fn of(looks: &[Look], all_ms: u32, wide: f32) -> Guard
```

Walks through the film at 60 pictures a second. A flash is a rise by a tenth or more; from the fourth within a second on, the light stays where it was until it wants to go down again.

## Guard::now

```rust
pub fn now(&self, look: &Look, ms: u32, all_ms: u32, wide: f32) -> f32
```

How bright the flash of a look is at a moment, after the rule. This is what the formulas know as `flash`.

### Behaviours

- `never more than three flashes in a second`
- `the flashes of all effects are counted together`
- `red flashes are softer`
- `every ready made flash is safe wherever its sliders stand`
