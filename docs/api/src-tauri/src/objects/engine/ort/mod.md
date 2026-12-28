# src-tauri/src/objects/engine/ort/mod.rs

Runs an ONNX model: numbers in, numbers out.

## Tensor

```rust
pub struct Tensor { pub shape: Vec<i64>, pub data: Vec<f32> }
```

Numbers and their shape. Whatever kind the model uses, here they are always `f32`.

## Model

```rust
pub struct Model { session: Any, takes: HashMap<String, (Kind, usize)>, of: Rc<Runtime> }
```

One file, ready to run.

## Model::open

```rust
pub fn open(of: &Rc<Runtime>, file: &File) -> Result<Model, String>
```

Loads a model, on the graphics card if there is one.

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
