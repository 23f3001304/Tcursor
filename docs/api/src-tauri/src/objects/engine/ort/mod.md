# src-tauri/src/objects/engine/ort/mod.rs

Runs an ONNX model: numbers in, numbers out.

## Tensor

```rust
pub struct Tensor { pub shape: Vec<i64>, pub data: Vec<f32> }
```

Numbers and their shape. Whatever kind the model uses, here they are always `f32`.

## threads

```rust
fn threads() -> i32
```

How many threads work on the processor: half of the cores, 8 at most. With all 24 cores of the computer it was measured on, one look took 11 s, with 8 it took 4.

There the runtime is also told to give its memory back after every step. Otherwise it keeps all it ever took between two pictures: 6 GB in place of 1 while a thing is followed, 2.5 GB at the highest point. It is as fast either way.

## Model

```rust
pub struct Model { session: Any, takes: HashMap<String, (Kind, usize)>, of: Rc<Runtime> }
```

One file, ready to run.

## Model::open

```rust
pub fn open(of: &Rc<Runtime>, file: &File, more: &[u8]) -> Result<Model, String>
```

Loads a model, on the graphics card if there is one. `more` is what `more()` has written, or nothing.

## Model::inputs

```rust
unsafe fn inputs(&self) -> Result<HashMap<String, (Kind, usize)>, String>
```

What the model takes: the name, the kind of numbers, and the number of directions.

## Model::run

```rust
pub fn run(&self, takes: &[(&str, &Tensor)], wants: &[&str]) -> Result<Vec<Tensor>, String>
```

Runs the model once and gives back the outputs named in `wants`, in that order.

## Model::given

```rust
fn given(&self, name: &str, t: &Tensor) -> Result<(Own<'_>, Vec<u8>), String>
```

A tensor for the library, in the kind of numbers the model wants. The bytes have to live as long as it does.

## Model::read

```rust
fn read(&self, value: Any) -> Result<Tensor, String>
```

An output as `f32`.
