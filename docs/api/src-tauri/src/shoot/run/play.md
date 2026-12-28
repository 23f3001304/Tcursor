# src-tauri/src/shoot/run/play.rs

Plays the steps on a stage and writes down what the hand does.

## PER_SEC

```rust
const PER_SEC: f32 = 60.0;
```

Pictures in a second.

## LONGEST

```rust
const LONGEST: f32 = 180.0;
```

The longest demo, in seconds.

## STILL

```rust
const STILL: u32 = 15;
```

How many pictures nothing may happen until a page is at rest.

## LEAD_IN

```rust
const LEAD_IN: f32 = 0.6;
```

How long it rests before the first step.

## HOLD

```rust
const HOLD: f32 = 1.2;
```

How long it rests after the last one.

## Stop

```rust
pub struct Stop { pub step: usize, pub why: String, pub person: bool, pub ask: bool }
```

Why a demo ended early: the step, the reason, whether the person can do this part, and whether they can allow it.

## Stop::from

```rust
fn from(why: String) -> Self
```

A reason before the first step.

## Kept

```rust
pub struct Kept { pub name: String, pub sort: Sort, pub nth: usize, pub at: Option<[f32; 2]> }
```

What the rehearsal found for a step, so that filming needs no model.

## Player

```rust
pub struct Player<'a>
```

A stage, eyes, a hand and what it did so far.

## Player::new

```rust
pub fn new(stage: &'a mut dyn Stage, eyes: &'a mut dyn Eyes, watch: &'a Watch, sharp: f32, known: Option<Vec<Kept>>) -> Self
```

Begins at a quiet place in the lower part of the picture. Without `known` it is the rehearsal.

## Player::secs

```rust
pub fn secs(&self) -> f32
```

How long it runs, in seconds.

## Player::ms

```rust
pub(super) fn ms(&self) -> u32
```

The same in milliseconds.

## Player::pass

```rust
pub(super) fn pass(&mut self) -> Result<bool, String>
```

One picture. Ends when the person stops it or the demo is too long.

## Player::wait

```rust
pub(super) fn wait(&mut self, secs: f32) -> Result<(), String>
```

Lets seconds pass.

## Player::rest

```rust
pub(super) fn rest(&mut self, secs: f32) -> Result<(), String>
```

Time for the eye, which a wished length makes longer or shorter.

## Player::settle

```rust
pub(super) fn settle(&mut self, most: f32) -> Result<(), String>
```

Waits until everything that began has come to an end.

## Player::touch

```rust
pub(super) fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String>
```

Moves or presses, and writes it down.

## Player::follow

```rust
pub(super) fn follow(&mut self, way: Vec<[f32; 2]>) -> Result<(), String>
```

Follows a way, one point for each picture.

## Player::glide

```rust
pub(super) fn glide(&mut self, to: [f32; 2], small: f32, seed: &str) -> Result<(), String>
```

Moves to a point the way a hand does.

## Player::shape

```rust
fn shape(&mut self) -> Result<(), String>
```

Notes the shape of the pointer.

## Player::play

```rust
pub fn play(&mut self, steps: &[Step]) -> Result<(), Stop>
```

Plays all steps with a rest before and after, and marks each of them.

## shape

```rust
fn shape(t: &Thing) -> CursorType
```

The shape of the pointer on a thing.
