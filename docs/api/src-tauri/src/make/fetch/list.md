# src-tauri/src/make/fetch/list.rs

Everything that can be fetched, each file with its address, size and SHA-256.

## File

```rust
pub struct File
```

One file. A zip is unpacked into a folder.

## File::zip

```rust
pub fn zip(&self) -> bool
```

Whether it is a zip.

## Pack

```rust
pub struct Pack
```

All files for one kind of making.

## SD

```rust
pub const SD: &str
```

The folder of stable-diffusion.cpp.

## KLEIN

```rust
pub const KLEIN: &str
```

The weights of the painter.

## WORDS

```rust
pub const WORDS: &str
```

The weights that read the words.

## VAE

```rust
pub const VAE: &str
```

The weights that turn it into pixels.

## VISION

```rust
pub const VISION: &str
```

The folder of vision.cpp.

## BIREFNET

```rust
pub const BIREFNET: &str
```

The weights that cut out.

## TRELLIS

```rust
pub const TRELLIS: &str
```

The folder of trellis.cpp.

## SOLID

```rust
pub const SOLID: &str
```

The folder of its weights.

## PICTURES

```rust
pub static PICTURES: Pack
```

For pictures, 5.4 GB.

## MODELS

```rust
pub static MODELS: Pack
```

For 3D models, 4.2 GB.

## named

```rust
pub fn named(key: &str) -> Option<&'static Pack>
```

A pack by its key.
