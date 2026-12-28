# src-tauri/src/export/looks/ink/art/stage/cast/apart.rs

Moves the parts of something away from each other.

## Cast::deep

```rust
pub fn deep(&self, k: &Known) -> (P3, f32)
```

The middle of a part, and how deep it is. A group is as deep as what is in it, and its middle is the middle of that. What was cut away counts too, so an eye does not leap when nothing is left of what it looks at.

## Cast::split

```rust
pub fn split(&mut self, a: &Apart, l: &Live, on: &Place, parts: &[Range<usize>]) -> [f32; 3]
```

Parts over each other get room between them, parts side by side go together, and the middle of all stays where it is. What was cut off still counts for their size. Gives how much larger all of it gets, so that an eye which looks at it steps back.
