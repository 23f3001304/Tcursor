# src-tauri/src/make/voice/ear.rs

The speech recognition of the captions as an `Ear`. It is used only when the person fetched it for them.

## FIRST

```rust
const FIRST: [&str; 4] = ["base.en", "base", "small.en", "tiny.en"];
```

The models in the order they are tried.

## Whisper

```rust
pub struct Whisper;
```

The ear.

## model

```rust
fn model(language: &str) -> Option<&'static ModelSpec>
```

A model that is there and knows the language.

## Whisper::set_up

```rust
pub fn set_up() -> Option<Self>
```

Nothing when no model is there.

## Whisper::hear

```rust
fn hear(&self, wav: &Path, language: &str, w: &Watch) -> Result<Vec<CaptionWord>, String>
```

The words of a file with their times.
