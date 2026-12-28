# src-tauri/src/export/looks/plan/window/order.rs

The order of the steps of one frame.

## Cast

```rust
pub struct Cast<'a> { pub shapes: Vec<&'a Told<'a>>, pub rest: Vec<&'a Told<'a>>, pub mid: P2, pub alpha: f32 }
```

What is on, sorted by what it is drawn on. `shapes` are the looks that give the window a shape of its own, from the innermost to the one that holds the others. `alpha` is how much of the window there is.

## Cast::of

```rust
pub fn of(told: &'a [Told<'a>], mid: P2, alpha: f32) -> Cast<'a>
```

Click shapes go inside: what a click does to the window happens on it, whatever the window has become.

## Cast::takes

```rust
pub fn takes(&self) -> Vec<f32>
```

How far each shape has taken over from what was there before it.

## Cast::shared

```rust
pub fn shared(&self) -> Shared
```

What all looks together say about the window in the finished picture. Things pinned to the window follow this.

## weights

```rust
pub fn weights(takes: &[f32]) -> Vec<f32>
```

The outer shape counts fully, each inner one only for as long as the ones around it come or go.

## hold

```rust
fn hold(d: &mut Draft, c: &Cast, held: &mut usize, n: usize)
```

Draws the first `n` shapes into the window's own picture, one into the other. `held` counts the ones that are in it already. A shape gets smaller on its way in, as its gear's `fit` says.

## stand

```rust
fn stand(d: &mut Draft, c: &Cast, held: &mut usize, n: usize, pen: bool)
```

Draws the window in space with the first `n` shapes. While the outer one comes or goes, the picture without it is drawn first and the two are mixed, so a second shape never starts with a jump.

## join

```rust
fn join(d: &mut Draft, all: &Shared, pen: bool)
```

The mix. With `pen` the picture below is the plain one, which has no pointer, so the step paints it there.

## draw

```rust
pub fn draw(d: &mut Draft, c: &Cast, before: bool, webcam: bool)
```

The whole frame: the redrawn scene or the shapes, the looks on the window, the pointer, the change-over, the webcam, light and words. A light that is `behind` goes under the webcam, or under the shape when the window is one.

When the window has no shape and a written effect, a flat ground or a graphic is among the looks, the pointer is painted before them, so they treat it like the rest of the window.

The pointer is painted once. A single shape does it itself. When the window's picture is needed more than once, it is painted on that picture and nowhere else. A drawing that shows the window (`@screen`) needs it there too: a flat window then gets it both on its picture and by itself, because the scene around the drawing does not use that picture.

### Behaviours

`order_tests.rs`: it follows the pointer from step to step for every pair of looks.
