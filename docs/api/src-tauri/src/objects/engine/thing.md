# src-tauri/src/objects/engine/thing.rs

A thing that somebody pointed at, followed from picture to picture (SAM 2.1 small, Apache 2.0).

## Constants

```rust
struct Constants { image_mean: [f32; 3], image_std: [f32; 3], memory_temporal_positional_encoding: Vec<Vec<f32>> }
```

The numbers that come with the model as a file.

## Seen

```rust
struct Seen { fields: Vec<f32>, place: Vec<f32>, note: Vec<f32> }
```

What the model remembers of one picture.

## Thing

```rust
pub struct Thing { encoder: Model, decoder: Model, attention: Model, memory: Model, ages: Model, known: Constants, ask: Ask, first: Option<Seen>, last: VecDeque<Seen>, since: usize }
```

The five parts of the model and what it remembers.

## tensor

```rust
fn tensor(shape: &[i64], data: Vec<f32>) -> Tensor
```

Short for a tensor.

## by_field

```rust
pub fn by_field(planes: &[f32], fields: usize) -> Vec<f32>
```

Turns planes into fields: all numbers of one place next to each other.

## back

```rust
pub fn back(have: usize, places: usize) -> impl Iterator<Item = usize>
```

Which of the remembered pictures stand at the places of the memory. With too few of them the oldest stands in for the rest.

## Thing::open

```rust
pub fn open(of: &Rc<Runtime>, folder: &Path, ask: &Ask) -> Result<Thing, String>
```

Loads all parts. A file with constants of another model is turned down.

## Thing::pointed

```rust
fn pointed(&self) -> (Vec<f32>, Vec<f32>)
```

The points and the box as the model takes them.

## Thing::remembered

```rust
fn remembered(&self, first: &Seen, features: &Tensor, place: &Tensor) -> Result<Tensor, String>
```

Mixes the picture with what is remembered of the first and the last ones.

## Thing::look

```rust
fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

Finds the thing at the points in the first picture and follows it in all others.
