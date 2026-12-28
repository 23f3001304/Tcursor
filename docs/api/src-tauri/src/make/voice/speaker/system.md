# src-tauri/src/make/voice/speaker/system.rs

The voices of Windows: always there, free, and exact about when they say what.

## MAKER

```rust
const MAKER: &str = "Microsoft ";
```

What every one of their names begins with.

## System

```rust
pub struct System(Box<dyn VoicePort>);
```

The speaker.

## System::new

```rust
pub fn new() -> Self
```

The real voices, and stand-ins in tests unless `TCURSOR_REAL_VOICE` is set.

## System::voices

```rust
fn voices(&self) -> Result<Vec<Voice>, String>
```

All that are installed.

## System::say

```rust
fn say(&self, o: &Order, w: &Watch, each: Each) -> Result<(), String>
```

Says the sentences one by one.
