# src-tauri/src/make/engine/mod.rs

The engines behind one small trait, and the choice between them.

## Order

```rust
pub struct Order<'a>
```

What an engine gets: the whole text, the size, the seed, the reference pictures, and a folder for its files.

## Engine

```rust
pub trait Engine
```

Makes the bytes of a PNG or a GLB. `clears` says whether it can leave the ground out, `seeded` whether the same seed gives the same thing.

## NOT_YET

```rust
const NOT_YET: &str
```

The error when the files are not there.

## NO_MODELS

```rust
const NO_MODELS: &str
```

The error when 3D models are off.

## key

```rust
pub(super) fn key(secrets: &dyn SecretPort, of: online::Which) -> Result<crate::ports::secrets::Secret, String>
```

The key of a service, or that it is missing.

## pick

```rust
pub fn pick(b: &Bench, secrets: &dyn SecretPort, what: What) -> Result<Box<dyn Engine>, String>
```

The engine the user picked, or why it is not ready. It never takes another one instead.
