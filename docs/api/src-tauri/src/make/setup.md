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

## Choice

```rust
pub struct Choice
```

What is kept in the file. Without a file: pictures on this computer, 3D models off, the usual folder.

## Change

```rust
pub struct Change
```

Only what changes.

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
