# src-tauri/src/objects/find/walk.rs

Goes through the pictures of an object.

## Span

```rust
pub struct Span { pub from: u64, pub at: u64, pub to: u64 }
```

Which pictures are looked at: from the one it was found in to the last, and from there back to the first.

## Span::of

```rust
pub fn of(o: &Object, all_ms: u32) -> Span
```

The pictures for the times of an object.

## Span::part

```rust
fn part(&self, seen: u64) -> f32
```

How much is done after so many pictures.

## Follow

```rust
pub trait Follow { fn begin(&mut self, ms: u32, px: &[u8]) -> Result<()>; fn next(&mut self, ms: u32, px: &[u8]) -> Result<()>; fn still(&mut self, ms: u32); fn end(&mut self) -> Result<()>; }
```

Somebody who follows an object and writes down where it is. `still` says that a picture is the same as the last one.

## both

```rust
pub fn both(roll: &Roll, span: &Span, w: &Watch, by: &mut dyn Follow) -> Result<()>
```

Goes both ways through the recording and tells how far it is after each picture.
