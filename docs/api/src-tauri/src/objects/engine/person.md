# src-tauri/src/objects/engine/person.rs

The person in front of the webcam: hair, hands and all (Longpipe matting, MIT).

## Person

```rust
pub struct Person { model: Model, size: (usize, usize), to: [usize; 4] }
```

The model and where the picture lies in its input.

## middle

```rust
pub fn middle((w, h): (usize, usize)) -> [usize; 4]
```

The largest box of the picture's shape that fits into the input, in its middle.

## Person::open

```rust
pub fn open(of: &Rc<Runtime>, folder: &Path, ask: &Ask) -> Result<Person, String>
```

Loads the model for pictures of this size.

## Person::look

```rust
fn look(&mut self, rgb: &[u8], _: bool) -> Result<Told, String>
```

How much of every point belongs to the person. When next to nothing does, nobody is there.
