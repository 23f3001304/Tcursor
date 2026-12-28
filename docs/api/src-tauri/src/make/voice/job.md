# src-tauri/src/make/voice/job.rs

One request, from the text to the file.

## BREATH

```rust
const BREATH: f32 = 340.0;
```

The silence between two sentences at the usual pace.

## LONG_BREATH

```rust
const LONG_BREATH: f32 = 600.0;
```

The silence after a sentence that trails off or announces something.

## APART

```rust
const APART: u32 = 700;
```

The silence between two sentences for speech recognition.

## Job

```rust
pub struct Job<'a> {
    pub speaker: Box<dyn Speaker>,
    pub voice: Voice,
    pub of: Say,
    pub kept: Kept,
    pub ear: Option<&'a dyn Ear>,
    pub w: &'a Watch,
    pub room: &'a Path,
}
```

What a request needs.

## breath

```rust
fn breath(line: &str) -> f32
```

The silence after a sentence.

## Job::name

```rust
fn name(&self, line: &str) -> String
```

The name of a sentence. Only what this voice listens to is in it.

## Job::tongue

```rust
fn tongue(&self) -> String
```

The language that is spoken.

## Job::say

```rust
fn say(&self, missing: &[String]) -> Result<(), String>
```

Has the sentences said that are missing.

## Job::keep

```rust
fn keep(&self, line: &str, said: Spoken) -> Result<(), String>
```

Trims one and finds its words: from the voice if it told, else from the sound.

## Job::listen

```rust
fn listen(&self, lines: &[String], ear: &dyn Ear) -> Result<(), String>
```

Lets speech recognition listen to every sentence whose words are only guessed, to all of them in one go. The text is known, so it is only asked when, not what.

## Job::joined

```rust
fn joined(&self, lines: &[String]) -> Result<Speech, String>
```

All sentences in one file with their pauses.

## Job::run

```rust
pub fn run(&self) -> Result<Speech, String>
```

The whole way.
