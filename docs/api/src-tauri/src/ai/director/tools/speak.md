# src-tauri/src/ai/director/tools/speak.rs

The tool `speak`. It says a narration, lays it on the timeline, and answers with when every word begins.

## PARAGRAPHS

```rust
const PARAGRAPHS: usize = 24;
```

The most paragraphs of one call.

## MOST

```rust
const MOST: usize = 120;
```

The most of one run, because at a service each costs money.

## PAUSE_MS

```rust
const PAUSE_MS: u32 = 500;
```

The pause between two paragraphs when none is given.

## BEFORE_MS

```rust
const BEFORE_MS: u32 = 400;
```

The rest before the first word on a scene of its own.

## AFTER_MS

```rust
const AFTER_MS: u32 = 900;
```

The rest after the last word there.

## SPEAK

```rust
pub const SPEAK: Tool;
```

As in `{"why": "Telling it", "say": ["One thought.", "And the next."]}`. Without `at` it makes a scene that is as long as the narration. With `id` it says one block again.

## told

```rust
fn told(w: &mut Workspace, asks: Vec<Say>) -> Result<Vec<Speech>, String>
```

Has the paragraphs said. When making is not set up it says so in words.

## words

```rust
fn words(w: &Workspace, s: &SoundItem) -> String
```

A block for the model: its id, its span, and a line for each sentence with the second of every word.

## reply

```rust
fn reply(w: &Workspace, ids: &[String], place: String) -> Reply
```

The answer. It also says when the end is cut off, and when the times are only worked out.

## again

```rust
fn again(w: &mut Workspace, id: &str, a: &Args) -> Result<Reply, String>
```

One block said again. What is not given stays as it was.

## made

```rust
fn made(acts: &[Act]) -> Option<String>
```

The block an op made.

## run

```rust
fn run(w: &mut Workspace, a: &Args) -> Result<Reply, String>
```

The tool. All of it is one step for the user.
