# src-tauri/src/shoot/run/shoot.rs

A demo on a website from beginning to end.

## Done

```rust
pub struct Done { pub secs: f32, pub marks: Vec<Mark>, pub tidied: Vec<String> }
```

How long it became, its steps, and what was done about cookie questions.

## calm

```rust
fn calm(wish: f32, whole: f32, rested: f32) -> f32
```

How much longer rests get for a wished length.

## shoot

```rust
pub fn shoot(shot: &Shot, paths: &ProjectPaths, web: Browser, eyes: &mut dyn Eyes, watch: &Watch) -> Result<Done, Stop>
```

Opens the page, rehearses, sets everything back, films and writes the recording.

## film

```rust
fn film(shot: &Shot, paths: &ProjectPaths, set: &mut Set, eyes: &mut dyn Eyes, watch: &Watch, size: (u32, u32), kept: Vec<super::Kept>, calm: f32) -> Result<Done, Stop>
```

The second half of it.
