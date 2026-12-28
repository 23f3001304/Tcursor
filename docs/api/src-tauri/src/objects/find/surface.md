# src-tauri/src/objects/find/surface.rs

Finds the sides of a card or a button in a picture of the screen.

## Sight

```rust
pub struct Sight<'a> { pub px: &'a [u8], pub w: i32, pub h: i32 }
```

A picture of the screen.

## apart

```rust
fn apart(a: [i32; 3], b: [i32; 3]) -> i32
```

How different two colours are.

## near

```rust
fn near(a: f32, b: f32) -> bool
```

Whether two shares of the picture are the same.

## is_row

```rust
fn is_row(all: &[[f32; 4]], [x, y, w, h]: [f32; 4]) -> bool
```

Whether a surface is one of several alike below each other, such as a row of a list.

## under

```rust
fn under(all: &[[f32; 4]], [x, y]: [f32; 2]) -> Option<[f32; 4]>
```

The smallest surface at a place. The head or the foot of a card is the card, a row of a list is a thing of its own.

## Sight::at

```rust
fn at(&self, x: i32, y: i32) -> [i32; 3]
```

The colour of a point.

## Sight::frame

```rust
fn frame(&self) -> Frame
```

The picture as the reader of screens takes it.

## Sight::line

```rust
fn line(&self, was: i32, (from, to): (i32, i32), upright: bool) -> i32
```

The line near a side across which the picture changes most.

## Sight::sides

```rust
fn sides(&self, [x, y, w, h]: [f32; 4]) -> [i32; 4]
```

The sides of a box in points.

## Sight::surfaces

```rust
fn surfaces(&self) -> Vec<[f32; 4]>
```

Every card, button and picture on it, with exact sides.

## Sight::plain

```rust
fn plain(&self) -> f32
```

How much of it has the same colour as what is around it. More than half of a page, and less than a sixth of a photo.

## Sight::page

```rust
fn page(&self) -> Option<Vec<[f32; 4]>>
```

The surfaces of a page or a program. None for a photo or a film.

## Sight::is_page

```rust
pub fn is_page(&self) -> bool
```

Whether it is a page or a program.

## Sight::under

```rust
pub fn under(&self, at: [f32; 2]) -> Option<[f32; 4]>
```

The card, the button or the picture at a place.

## Sight::on_page

```rust
pub fn on_page(&self, at: [f32; 2]) -> Option<[f32; 4]>
```

The same for a page only. A bar that stands alone is left to the model: it is the head of a window whose body has no clear edge.

## Sight::is_bar

```rust
fn is_bar(&self, [_, _, w, h]: [f32; 4]) -> bool
```

Whether a surface is a bar and not a card.

## Sight::with_head

```rust
fn with_head(&self, all: &[[f32; 4]], [x, y, w, h]: [f32; 4]) -> [f32; 4]
```

A window with the bar that lies on top of it.

## Sight::exact

```rust
pub fn exact(&self, rect: [f32; 4]) -> [f32; 4]
```

The same box with its sides where the picture has them, when they are only a few points away.

## Sight::corners

```rust
pub fn corners(&self, rect: [f32; 4]) -> f32
```

How round the corners are, from where each of the first rows begins.
