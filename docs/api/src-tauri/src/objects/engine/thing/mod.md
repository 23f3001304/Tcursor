# src-tauri/src/objects/engine/thing/mod.rs

A thing that somebody pointed at, followed from picture to picture (SAM 2.1 small, Apache 2.0).

## Constants

```rust
struct Constants { image_mean: [f32; 3], image_std: [f32; 3], memory_temporal_positional_encoding: Vec<Vec<f32>> }
```

The numbers that come with the model as a file.

## Thing

```rust
pub struct Thing { encoder: Model, decoder: Decoder, attention: Model, memory: Model, ages: Model, known: Constants, times: Ages, lies: Option<Tensor>, ask: Ask, kept: Memory }
```

The five parts of the model and what it remembers. `lies` says where each field is. It is the same for every picture, so it is only asked for once.

## Seen

```rust
type Seen = [Tensor; 4]
```

What the model sees in one picture, from fine to coarse, and the coarse one for a picture without a memory.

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

## own

```rust
fn own(t: &Tensor) -> Tensor
```

The coarse picture field by field, as the attention takes it.

## larger

```rust
pub fn larger(mask: &[f32], from: usize, to: usize) -> Vec<f32>
```

A square mask at another size, smooth between its fields. The memory wants the mask at the size of the picture of the model.

## Thing::open

```rust
pub fn open(of: &Rc<Runtime>, folder: &Path, ask: &Ask) -> Result<Thing, String>
```

Loads all parts. A file with constants of another model is turned down.

## Thing::seen

```rust
fn seen(&mut self, rgb: &[u8]) -> Result<Seen, String>
```

What the model sees in a picture.

## Thing::remembered

```rust
fn remembered(&self, [_, _, coarse, _]: &Seen) -> Result<Tensor, String>
```

Mixes the picture with what is remembered of the first and the last ones.

## Thing::pointed

```rust
fn pointed(&self, rgb: &[u8], seen: &Seen) -> Result<(Look, f32), String>
```

What somebody means who points at it: the whole thing (`pick/mod.md`) or just what the model finds. The number says whether it is there at all.

## Thing::kept

```rust
fn kept(&self, coarse: &Tensor, look: &Look, there: f32, first: bool) -> Result<Kept, String>
```

What is remembered of one picture.

## means_all

```rust
fn means_all(ask: &Ask, page: bool) -> bool
```

Whether the whole thing is meant. Clicks that only add mean it. A box, or a click that takes away, means just what the model finds for it. So do two clicks on a page: with one of them somebody has got the card, and now means something on it.

## is_there

```rust
fn is_there(there: f32, score: f32) -> bool
```

Whether the thing is in a picture that follows. When it is gone, after a cut or behind something, the model likes to find something else, but then its two numbers together are low: up to 0.6, against 0.85 and more for the thing itself.

## Thing::look

```rust
fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

Finds the thing at the points in the first picture and follows it in all others. A picture without it is not remembered, so it is known again when it comes back.
