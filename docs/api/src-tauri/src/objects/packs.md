# src-tauri/src/objects/packs.rs

The files of the models that find people and things: address, size and hash of one fixed version each (`packs/mod.md`).

## RUNTIME

```rust
pub const RUNTIME: &str = "runtime";
```

The folder of ONNX Runtime.

## RUNTIME_LIBRARY

```rust
pub const RUNTIME_LIBRARY: &str = "onnxruntime.dll";
```

Its library.

## CARD

```rust
pub const CARD: &str = "card";
```

The folder of the part that works on the graphics card.

## CARD_LIBRARY

```rust
pub const CARD_LIBRARY: &str = "onnxruntime_providers_webgpu.dll";
```

Its library.

## ENCODER

```rust
pub const ENCODER: &str = "things/vision_encoder.onnx";
```

Reads a picture.

## DECODER

```rust
pub const DECODER: &str = "things/mask_decoder.onnx";
```

Draws the shape.

## ATTENTION

```rust
pub const ATTENTION: &str = "things/memory_attention.onnx";
```

Looks up what the thing looked like before.

## MEMORY

```rust
pub const MEMORY: &str = "things/memory_encoder.onnx";
```

Remembers it.

## AGES

```rust
pub const AGES: &str = "things/pointer_tpos.onnx";
```

How old a memory is.

## CONSTANTS

```rust
pub const CONSTANTS: &str = "things/constants.json";
```

Numbers that belong to the model.

## PEOPLE

```rust
pub const PEOPLE: &str = "people/matting_landscape.onnx";
```

Cuts out people.

## FINDING

```rust
pub static FINDING: Pack = Pack
```

Everything that finds objects: ONNX Runtime (MIT), SAM 2.1 small (Apache 2.0) and Longpipe (MIT).
