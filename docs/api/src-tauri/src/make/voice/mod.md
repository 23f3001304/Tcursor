# src-tauri/src/make/voice/mod.rs

Saying a text. A request in plain data becomes one clean file and the time of every word. Whoever speaks, the way is the same: sentence by sentence, trimmed, joined and levelled, and nothing is said twice.

## Ear

```rust
pub trait Ear {
    fn hear(&self, wav: &Path, language: &str, w: &Watch) -> Result<Vec<CaptionWord>, String>;
}
```

Speech recognition, for a voice that does not say when it says what.

## speak

```rust
pub fn speak(b: &Bench, secrets: &dyn SecretPort, ear: Option<&dyn Ear>, of: Say, w: &Watch) -> Result<Speech, String>
```

Says something and keeps it. Sentences that were said before in the same way are taken from what is kept, so after a change only the changed sentence is made.
