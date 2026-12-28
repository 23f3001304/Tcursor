# src-tauri/src/make/clean/mod.rs

Makes a painted picture usable: cut out, cropped, without a seam.

## heal

Closes the hole that a thing leaves in a photograph. See `heal.md`.

## SEEN

```rust
const SEEN: u8
```

From this opacity on a pixel counts.

## COVERS

```rust
const COVERS: [f32; 2]
```

How much of a picture a thing that was cut out may cover.

## good

```rust
pub fn good(p: &Pixels) -> bool
```

Whether there is a thing left, and not nothing or everything.

## cropped

```rust
pub fn cropped(p: &Pixels) -> Pixels
```

Only the thing, with a little room.
