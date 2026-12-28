# src-tauri/src/make/voice/speaker/here.rs

Voices that audio.cpp makes on this computer. All sentences go into one JSON file, so that the model is read once.

## Here

```rust
pub struct Here {
    b: Bench,
    program: PathBuf,
}
```

The program and where everything lies.

## Here::new

```rust
pub fn new(b: &Bench) -> Option<Self>
```

Nothing before the small pack is there.

## Here::command

```rust
fn command(&self, large: bool, asks: &Path, out: &Path) -> Command
```

How the program is called. Phonon runs on the processor, Qwen3-TTS on the graphics card.

## Here::asks

```rust
fn asks(&self, o: &Order, large: Option<&str>) -> serde_json::Value
```

The requests: numbers in words for Phonon, the language and how to say it for Qwen3-TTS.
