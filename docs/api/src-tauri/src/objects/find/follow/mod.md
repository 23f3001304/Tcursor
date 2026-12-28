# src-tauri/src/objects/find/follow/mod.rs

Follows a box of a recorded screen by comparing pictures. A page scrolls by whole points, so the box is found again exactly.

## Follower

```rust
pub struct Follower { size: Way, at: Way, first: Marks, last: Marks, was: Vec<u8>, gone: bool }
```

Where the box is, how it looked first and last, and the picture before.

## shown

```rust
fn shown((x, y): Way, (w, h): Way, pic: Grey) -> f32
```

How much of the box is in the picture.

## Follower::new

```rust
pub fn new(pic: Grey, rect: [f32; 4]) -> Follower
```

Starts with the picture it was found in.

## Follower::next

```rust
pub fn next(&mut self, pic: Grey) -> Option<Way>
```

Where it is in the next picture. When it has changed how it looks, it stays where it is or goes along with what moves around it. None while it is out of the picture.

## Follower::marks

```rust
fn marks(&self, pic: Grey) -> Marks
```

Its marks as it looks now.

## Follower::carried

```rust
fn carried(&self, pic: Grey) -> Option<Way>
```

Where it is when it goes along with everything above and below it that has changed.
