# src-tauri/src/shoot/job.rs

Whole jobs on a website, for the window of TCursor and for an AI: film a list, propose one, look at a page.

## new_name

```rust
pub fn new_name() -> String
```

A name for a new recording, like that of any other.

## ready

```rust
fn ready(at: &str, tall: bool, web: Option<Browser>) -> Result<Set, String>
```

A page that is open, with its time held and the door closed.

## film

```rust
pub fn film(shot: &Shot, web: Option<Browser>, watch: &Watch) -> Result<(PathBuf, Done), Stop>
```

Films a demo into a new recording and puts it at the top of the list of recordings.

## propose

```rust
pub fn propose(at: &str, show: &str, tall: bool, watch: &Watch) -> Result<Vec<Step>, String>
```

The steps TCursor would take, found by the model, or a calm walk down the page without one.

## look

```rust
pub fn look(shot: &Shot, after: &[Step], watch: &Watch) -> Result<String, Stop>
```

The page of `shot` in words and boxes, after some steps if there are any.
