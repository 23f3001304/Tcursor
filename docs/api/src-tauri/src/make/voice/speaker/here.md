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

How the program is called. Both voices run on the processor: Phonon is small, and Qwen3-TTS took 7 s there for a sentence and 21 s on the graphics card, with 2.5 GB of it.

## Here::asks

```rust
fn asks(&self, o: &Order, large: Option<&str>) -> serde_json::Value
```

The requests: numbers in words for Phonon, the language and how to say it for Qwen3-TTS.
