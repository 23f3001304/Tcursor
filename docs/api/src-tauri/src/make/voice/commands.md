# src-tauri/src/make/voice/commands.rs

What the interface asks for.

## SPEAKING

```rust
static SPEAKING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
```

Whether something is being said, and how it is stopped.

## Speakers

```rust
pub struct Speakers {
    by: &'static str,
    voices: Vec<Voice>,
    usual: String,
    told: bool,
}
```

Who speaks, all voices, the usual one, and whether words on how to say it are understood.

## aside

```rust
async fn aside<T: Send + 'static>(f: impl FnOnce(&Bench) -> Result<T, String> + Send + 'static) -> Result<T, String>
```

Work off the thread of the window.

## say

```rust
fn say(b: &Bench, of: Say, w: &Watch) -> Result<Speech, String>
```

`speak` with what the person has set up.

## voice_list

```rust
pub async fn voice_list() -> Result<Speakers, String>
```

The voices that can be picked now.

## voice_say

```rust
pub async fn voice_say(app: tauri::AppHandle, folder: String, of: Say) -> Result<Speech, String>
```

Says something, tells how far it is with `voice-now`, and puts the file into the project. The block is made by the edit that follows.

## voice_stop

```rust
pub fn voice_stop()
```

Stops it.

## sample

```rust
fn sample(language: &str) -> &'static str
```

The sentence of a sample in the language of the voice.

## voice_sample

```rust
pub async fn voice_sample(voice: String) -> Result<tauri::ipc::Response, String>
```

The bytes of a sample. It is said once and kept.
