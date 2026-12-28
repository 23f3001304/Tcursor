# src-tauri/src/objects/engine/thing/decoder.rs

The part of the model that draws the masks.

## all_four

```rust
fn all_four() -> Vec<u8>
```

What is added to the file of the decoder. It works out four masks, from a small part to the whole thing, but gives back only the one it likes best. The added nodes give back all four, what it thinks of each, and the note that belongs to each.

## Answer

```rust
pub struct Answer { pub own: Look, pub there: f32, pub all: Vec<Look> }
```

The mask the model likes best, whether the thing can be seen (above 0), and all four when they were asked for.

## Decoder::open

```rust
pub fn open(of: &Rc<Runtime>, file: &Path) -> Result<Decoder, String>
```

Loads the decoder with the added outputs.

## Decoder::answer

```rust
pub fn answer(&self, seen: &Seen, on: &Tensor, at: &[[f32; 3]], all: bool) -> Result<Answer, String>
```

Asks for a mask. `at` has places in points of the model and what each says: on the thing, beside it, or the corner of a box.
