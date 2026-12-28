# src-tauri/src/make/online/tripo.rs

3D models from Tripo: sends the picture, orders the model, asks until it is done, and fetches the GLB.

## HOST

```rust
const HOST: &str
```

The address.

## MODEL

```rust
const MODEL: &str
```

The model.

## FACES

```rust
const FACES: u32
```

The most faces.

## Tripo

```rust
pub struct Tripo
```

The service with a key.

## bad

```rust
fn bad(status: u16, body: &Value) -> Bad
```

Reads its errors.

## Tripo::new

```rust
pub fn new(key: Secret) -> Self
```

With the real address.

## Tripo::ask

```rust
fn ask(&self, way: &str, body: Body, w: &Watch) -> Result<Value, String>
```

One request, and the `data` of its answer.

## name

```rust
fn name(v: &Value) -> Result<&str, String>
```

A text in an answer that has to be there.
