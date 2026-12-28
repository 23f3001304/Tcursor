# src-tauri/src/ports/voice.rs

The voices of the system.

## SystemVoice

```rust
pub struct SystemVoice {
    pub name: String,
    pub language: String,
    pub woman: bool,
}
```

A voice: its name, its language, and whether it is that of a woman.

## Spoken

```rust
pub struct Spoken {
    pub wav: Vec<u8>,
    pub marks: Vec<(usize, u32)>,
}
```

A sound file and when each word begins: the letter in the text and the ms in the sound.

## VoicePort

```rust
pub trait VoicePort: Send + Sync {
    fn voices(&self) -> Vec<SystemVoice>;
    fn say(&self, text: &str, voice: &str, pace: f32) -> Result<Spoken, String>;
}
```

What a system must be able to do.
