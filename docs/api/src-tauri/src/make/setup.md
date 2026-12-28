# src-tauri/src/make/setup.rs

What the user picked about making, kept in `make.json` beside the other settings, and where things lie.

## Pictures

```rust
pub enum Pictures
```

On this computer, at Google or at OpenAI.

## Models

```rust
pub enum Models
```

Off, on this computer or at Tripo.

## Voices

```rust
pub enum Voices {
    Windows,
    Here,
    Google,
    Elevenlabs,
}
```

Who speaks: Windows, programs on this computer, Google or ElevenLabs.

## Choice

```rust
pub struct Choice {
    pub pictures: Pictures,
    pub models: Models,
    pub voices: Voices,
    pub voice: String,
    pub folder: Option<PathBuf>,
}
```

What is kept in the file. Without a file: pictures on this computer, 3D models off, the voices of Windows, the usual folder. `voice` is the one that speaks when a request names none.

## Change

```rust
pub struct Change {
    pub pictures: Option<Pictures>,
    pub models: Option<Models>,
    pub voices: Option<Voices>,
    pub voice: Option<String>,
    pub folder: Option<PathBuf>,
}
```

Only what changes. The voice is forgotten when somebody else speaks.

## Choice::with

```rust
pub fn with(self, c: Change) -> Self
```

The choice after a change.

## FOLDER

```rust
const FOLDER: &str
```

The name of the folder of ours, also inside a folder the user picked.

## BENCH

```rust
pub const BENCH: &str = "TCURSOR_BENCH";
```

Only in tests: the environment variable that names a folder which stands for the user's own, so that a trial of the real engines never touches it.

## Bench

```rust
pub struct Bench
```

The folders a job works with: the user's TCursor data, the shelf and the takes. Tests have their own.

## Bench::of_user

```rust
pub fn of_user() -> Self
```

The real ones.

## Bench::file

```rust
fn file(&self) -> PathBuf
```

The file of the choice.

## Bench::choice

```rust
pub fn choice(&self) -> Choice
```

What is picked now.

## Bench::choose

```rust
pub fn choose(&self, c: Change) -> Result<Choice, String>
```

Changes and keeps it.

## Bench::folder

```rust
pub fn folder(&self) -> PathBuf
```

Where engines and weights are, or will be.

## Bench::has

```rust
pub fn has(&self, pack: &fetch::Pack) -> bool
```

Whether all of a pack is there.

## Bench::voices

```rust
pub fn voices(&self) -> PathBuf
```

Where everything that was said is kept.
