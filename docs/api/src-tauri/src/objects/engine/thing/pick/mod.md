# src-tauri/src/objects/engine/thing/pick/mod.rs

Which of the four answers of the model somebody means who clicks on a thing.

The model gives a part, a larger part and the whole thing for one click, and likes the parts best: for a click on the door of a car it takes the door. Whoever clicks on a car means the car. So the last answer, the whole, is taken unless it is no thing at all: too blurred at its edge, or nearly everything in the picture. A part is still found with a box, with a click that takes away, or with a second click on a page. Measured with one click on 40 pictures put together from photos: 194 of 218 clicks found more than 0.9 of the thing, before it was about half.

## Look

```rust
pub struct Look { pub mask: Vec<f32>, pub score: f32, pub note: Vec<f32> }
```

One answer of the model.

## Look::only

```rust
pub fn only(mut self, s: &Shape) -> Look
```

The mask without its specks.

## Scene

```rust
pub struct Scene<'a> { pub clicks: &'a [[f32; 2]], pub page: bool, pub wide: f32 }
```

What is known about the picture: the clicks, whether it is a page or a program, and how much wider than high a field is.

## Seen

```rust
struct Seen { look: Look, shape: Shape, again: Option<(Look, Shape)>, sure: f32 }
```

An answer, the second answer for the box around it, and how far both are the same.

## Seen::good

```rust
fn good(&self) -> f32
```

What the model thinks of it, or how sure it is when it is asked again.

## Seen::part

```rust
fn part(&self) -> f32
```

How much of the picture it takes.

## Seen::card

```rust
fn card(&self, wide: f32) -> bool
```

Whether it is a card or a button: a box with a clear edge.

## Seen::bar_of

```rust
fn bar_of(&self, o: &Seen) -> bool
```

Whether it is the bar at the head or the foot of the other one.

## Seen::best

```rust
fn best(self) -> Look
```

The second answer, which has the cleaner edge, when it is still all of the thing.

## on_page

```rust
fn on_page(all: &[Seen], wide: f32) -> Option<usize>
```

On a page: the smallest card or, without one, the smallest thing that is no letter. A bar at the head of a window is the window.

## in_photo

```rust
fn in_photo(all: &[Seen], last: Option<usize>, clicks: &[[f32; 2]]) -> Option<usize>
```

In a photo or a film: the whole thing. A part with a very clear edge, such as one stone on another, is only given up for a whole that is clear too.

## whole

```rust
pub fn whole(all: Vec<Look>, at: &Scene, mut again: impl FnMut([usize; 4]) -> Result<Look, String>) -> Result<Option<Look>, String>
```

The answer somebody means. `again` asks the model for what is in a box.
