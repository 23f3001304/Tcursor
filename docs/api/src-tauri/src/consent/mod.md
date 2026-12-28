# src-tauri/src/consent/mod.rs

What the person allowed an AI to do on this computer: film on a website, send certain words there, and run its scripts in another program for one project. An AI may work in another process than the window of TCursor, so questions and answers are files in the folder `allowed` beside the settings.

## What

```rust
pub enum What { Site { host: String }, Words { host: String, words: String }, Scripts { program: String, project: String } }
```

The thing that is asked for: the host of a website, words that a demo sends to it (a yes counts for these words only), or scripts of a program in one project.

## Ask

```rust
pub struct Ask { pub id: String, pub what: What, pub text: String, pub at_ms: u64 }
```

An open question with the steps or the script it is about.

## LOOK_UP

```rust
const LOOK_UP: Duration = Duration::from_millis(250);
```

How often is looked whether an answer came.

## OLD_MS

```rust
const OLD_MS: u64 = 15 * 60 * 1000;
```

After this time a question is no longer shown.

## Desk

```rust
pub struct Desk { folder: PathBuf }
```

The folder with the answers and the open questions.

## now_ms

```rust
fn now_ms() -> u64
```

The time now.

## read

```rust
fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T>
```

Reads a file, or nothing.

## Desk::of_user

```rust
pub fn of_user() -> Self
```

The one of the person at this computer.

## Desk::at

```rust
pub fn at(folder: PathBuf) -> Self
```

One in a certain folder, for tests.

## Desk::list

```rust
fn list(&self) -> PathBuf
```

The file with everything that was allowed.

## Desk::question

```rust
fn question(&self, id: &str) -> PathBuf
```

The file of one question.

## Desk::granted

```rust
pub fn granted(&self, what: &What) -> bool
```

Whether the person said yes to this before.

## Desk::grant

```rust
fn grant(&self, what: What) -> Result<(), String>
```

Writes a yes down. Only an answer in the window of TCursor leads here.

## Desk::waiting

```rust
pub fn waiting(&self) -> Vec<Ask>
```

The open questions, the oldest first.

## Desk::answer

```rust
fn answer(&self, id: &str, yes: bool) -> Result<(), String>
```

The answer to one question. A no is not kept: the same thing may be asked again another day.

## Desk::ask

```rust
pub fn ask(&self, what: What, text: &str, wait: Duration, watch: &Watch) -> Result<(), String>
```

Asks and waits a while. Goes on at once when the person said yes before. The errors are written for an AI.
