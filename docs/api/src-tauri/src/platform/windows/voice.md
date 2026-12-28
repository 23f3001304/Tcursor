# src-tauri/src/platform/windows/voice.rs

The voices of Windows through `Windows.Media.SpeechSynthesis`. Nothing is played: the sound comes back as a file.

## Win32Voice

```rust
pub struct Win32Voice;
```

The port.

## TICKS_A_MS

```rust
const TICKS_A_MS: i64 = 10_000;
```

Windows counts time in steps of 100 ns.

## voices

```rust
fn voices() -> Result<Vec<SystemVoice>>
```

All voices that are installed.

## letters

```rust
fn letters(text: &str, steps: usize) -> usize
```

The letter that belongs to a place in the text, which Windows counts in UTF-16.

## say

```rust
fn say(text: &str, voice: &str, pace: f32) -> Result<Spoken>
```

Says a text at a pace and reads the word boundaries out of the stream.
