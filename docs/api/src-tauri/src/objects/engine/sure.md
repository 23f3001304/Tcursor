# src-tauri/src/objects/engine/sure.rs

The same model on the graphics card or on the processor. A card may have a driver that cannot do it, or be filled by another program between the question and the work, and then nobody should have to do anything.

## Begin

```rust
type Begin = Box<dyn Fn(bool) -> Result<Box<dyn Eyes>, String>>;
```

Loads the model, on the card or not.

## Sure

```rust
pub struct Sure { begin: Begin, eyes: Result<Box<dyn Eyes>, String>, on_card: bool }
```

The model that is loaded, and where it runs.

## Sure::begin

```rust
pub fn begin(on_card: bool, begin: Begin) -> Result<Sure, String>
```

Loads it on the card when there is room, and on the processor when that fails. When neither works, the reason of the second is given.

## Sure::leave_card

```rust
fn leave_card(&mut self)
```

Frees the one on the card, then loads the one for the processor.

## Sure::once

```rust
fn once(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

Looks at one picture with what is loaded.

## Sure::look

```rust
fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

Looks at one picture. When the card fails at a first picture, the processor looks at it again and stays. In the middle it says so instead: a thing is followed from the pictures before, and those are gone with the card.
