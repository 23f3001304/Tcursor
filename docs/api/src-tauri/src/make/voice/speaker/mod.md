# src-tauri/src/make/voice/speaker/mod.rs

Somebody who can speak: the voices of Windows, a program on this computer, or a service.

## Voice

```rust
pub struct Voice {
    pub name: String,
    pub about: String,
    pub language: String,
    pub told: bool,
    pub id: String,
}
```

A voice: its name, what it is like, its language, whether it understands in words how to say something, and how its service calls it.

## Order

```rust
pub struct Order<'a> {
    pub lines: &'a [String],
    pub voice: &'a Voice,
    pub of: &'a Say,
    pub room: &'a Path,
}
```

What a speaker gets: the sentences, the voice, the request, and an empty folder.

## Each

```rust
pub type Each<'a> = &'a mut dyn FnMut(usize, Spoken) -> Result<(), String>;
```

Who takes each sentence as soon as it was said.

## Speaker

```rust
pub trait Speaker {
    fn name(&self) -> &'static str;
    fn voices(&self) -> Result<Vec<Voice>, String>;
    fn paced(&self) -> bool {
        false
    }
    fn say(&self, o: &Order, w: &Watch, each: Each) -> Result<(), String>;
}
```

What every one of them can do. It hands over one sound file for each sentence, with the times of the words if it knows them, and each at once, so that nothing that was paid for gets lost.

## pick

```rust
pub fn pick(b: &Bench, secrets: &dyn SecretPort) -> Result<Box<dyn Speaker>, String>
```

The one the person picked. When it is not ready the answer is an error and never another one.

## names

```rust
fn names(all: &[Voice]) -> String
```

The names of the voices, for an answer.

## tongue

```rust
pub fn tongue(language: &str) -> String
```

`en` of `en-US`.

## voice

```rust
pub fn voice(all: &[Voice], of: &Say, usual: &str) -> Result<Voice, String>
```

The voice of a request: the one it names, else the usual one, else the first that speaks the language.
