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

## AUDIO

```rust
pub const AUDIO: &str = "audio";
```

Where the program audio.cpp lies.

## PHONON

```rust
pub const PHONON: &str = "voices/phonon-31m-en-q8_0.gguf";
```

The small English model.

## QWEN

```rust
pub const QWEN: &str = "voices/qwen3-tts-12hz-1.7b-customvoice-q8_0.gguf";
```

The larger one, which speaks ten languages.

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

## VOICES

```rust
pub static VOICES: Pack;
```

The program, Phonon and five of its voices, 146 MB.

## EXPRESSIVE

```rust
pub static EXPRESSIVE: Pack;
```

Qwen3-TTS, 2.8 GB. It speaks with the program of `VOICES`.

## ALL

```rust
pub static ALL: [&Pack; 4] = [&PICTURES, &MODELS, &VOICES, &EXPRESSIVE];
```

All packs.

## named

```rust
pub fn named(key: &str) -> Option<&'static Pack>
```

A pack by its key.
