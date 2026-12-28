# src-tauri/src/objects/find/follow/marks.rs

Points of a picture that are easy to find again.

## Mark

```rust
type Mark = [(i32, i32, u8); 2]
```

Two points on both sides of an edge, and how bright each was. A single point would also fit any plain surface of that brightness.

## Marks

```rust
pub struct Marks { all: Vec<Mark> }
```

Marks of an area, counted from its corner.

## Grey

```rust
pub struct Grey<'a> { pub px: &'a [u8], pub w: i32, pub h: i32 }
```

A grey picture.

## Grey::at

```rust
pub fn at(&self, x: i32, y: i32) -> Option<u8>
```

How bright a point is. None outside of the picture.

## Grey::edge

```rust
fn edge(&self, x: i32, y: i32) -> (u8, Way)
```

How clear the edge to the next point is, and in which direction.

## Marks::of

```rust
pub fn of(pic: Grey, [x, y, w, h]: Area, wanted: impl Fn(i32, i32) -> bool) -> Marks
```

The clearest point of every small field of an area.

## Marks::enough

```rust
pub fn enough(&self) -> bool
```

Whether there are enough of them to follow.

## Marks::missing

```rust
fn missing(&self, pic: Grey, at: Way, most: usize) -> Option<f32>
```

How many of them are not found at a place, as a share.

## Marks::are_at

```rust
pub fn are_at(&self, pic: Grey, at: Way) -> bool
```

Whether they are at a place.

## Marks::find

```rust
pub fn find(&self, pic: Grey, places: impl Iterator<Item = Way>) -> Option<Way>
```

The place where most of them are.

## places

```rust
pub fn places(at: Way, far: i32) -> impl Iterator<Item = Way>
```

Places to look at, the nearest first: up and down, then sideways, then a little in every direction.
