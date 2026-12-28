# src-tauri/src/packs/told.rs

What the page of the models is told.

## State

```rust
pub enum State { Missing, Part, Waiting, Fetching, Failed, Ready }
```

How one of them is.

## Line

```rust
pub struct Line { pub key: &'static str, pub bytes: u64, pub have: u64, pub state: State, pub why: String }
```

One of them: its size, how much is there, and why it failed.

## All

```rust
pub struct All { pub nth: u64, pub packs: Vec<Line>, pub folder: PathBuf, pub free: Option<u64>, pub card: Option<Card>, pub moving: bool, pub why: String }
```

The whole page. Answers and events overtake each other, so each has a number, and the higher one counts.

## Now

```rust
pub enum Now { All(All), Far(&'static str, f32) }
```

Something changed, or how far one of them is.
