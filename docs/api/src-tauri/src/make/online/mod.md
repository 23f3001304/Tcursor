# src-tauri/src/make/online/mod.rs

The services that make pictures and models with the user's own key.

## Which

```rust
pub enum Which {
    Google,
    Openai,
    Tripo,
    Elevenlabs,
}
```

Google, OpenAI, Tripo or ElevenLabs. One key is enough for everything a service makes.

## Which::ALL

```rust
pub const ALL: [Which; 4] = [
    Which::Google,
    Which::Openai,
    Which::Tripo,
    Which::Elevenlabs,
];
```

All three.

## Which::name

```rust
pub fn name(self) -> &'static str
```

Its name for people.

## Which::key

```rust
pub fn key(self) -> &'static str
```

The name its key is kept under.
