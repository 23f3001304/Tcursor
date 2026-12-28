# src-tauri/src/objects/engine/thing/memory.rs

What the model remembers of the pictures it has seen, in the order it wants.

## Kept

```rust
pub struct Kept { pub fields: Vec<f32>, pub place: Vec<f32>, pub note: Vec<f32> }
```

What is remembered of one picture.

## Ages

```rust
pub struct Ages(Vec<Vec<f32>>)
```

For each step back a row of numbers that says how long ago it was.

## Ages::new

```rust
pub fn new(all: Vec<Vec<f32>>) -> Option<Ages>
```

None when the rows belong to another model.

## Memory

```rust
pub struct Memory { first: Option<Kept>, last: VecDeque<Kept>, since: usize }
```

The picture it was pointed at in, and the last ones, the newest first.

## back

```rust
pub fn back(have: usize, places: usize) -> impl Iterator<Item = usize>
```

Which of the remembered pictures stand at the places of the memory. With too few of them the oldest stands in for the rest.

## Memory::is_empty

```rust
pub fn is_empty(&self) -> bool
```

Whether nothing was found yet.

## Memory::begin

```rust
pub fn begin(&mut self, k: Kept)
```

Forgets everything and starts with this picture.

## Memory::add

```rust
pub fn add(&mut self, k: Kept)
```

One more picture.

## Memory::told

```rust
pub fn told(&self, ages: &Ages, aged: impl FnOnce(&Tensor) -> Result<Tensor, String>) -> Result<[Tensor; 2], String>
```

Everything it knows, and what says when it was. `aged` turns times into rows of numbers.
