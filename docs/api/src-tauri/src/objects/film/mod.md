# src-tauri/src/objects/film/mod.rs

The shape of an object over time, as a small film with one channel in the project's folder (`objects/<id>-<mark>.shape`). A picture that is the same as the one before is not written again, only the part of a picture that holds the object is kept, and it is packed. A box needs only its four numbers.

The file starts with `MAGIC`, then the size, the time it covers, the box around everything, and where the list of its pictures begins. The list is at the end.

## Seen

```rust
pub enum Seen { Nothing, Box([f32; 4]), Sheet(Vec<u8>) }
```

What there is of an object at one moment: nothing, a box in shares of the picture, or a sheet with one byte for each point (255 is all of it).

## Head

```rust
pub struct Head { pub size: (u32, u32), pub from_ms: u32, pub to_ms: u32, pub around: [f32; 4] }
```

`around` holds the object at every moment.

## Entry

```rust
struct Entry { ms: u32, len: u32, at: u64, part: [u16; 4] }
```

One picture of the film: from when on it is valid, and where its bytes are. `part` is the piece of the sheet that was kept.
