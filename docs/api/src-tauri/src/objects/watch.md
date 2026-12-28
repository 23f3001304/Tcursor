# src-tauri/src/objects/watch.rs

How somebody follows work that takes a while, and how it is stopped.

## STOPPED

```rust
pub const STOPPED: &str = "Stopped."
```

What the work answers when somebody has stopped it.

## RECORDING

```rust
pub const RECORDING: &str = "Nothing is looked for while a recording runs. It would slow your computer down. Try again afterwards."
```

What it answers when a recording has started.

## Now

```rust
pub struct Now { pub line: String, pub part: f32 }
```

A line in plain words, and how much of all of it is done.

## Watch

```rust
pub struct Watch { tell: Tell, stop: Arc<AtomicBool>, recording: Arc<AtomicBool>, span: [f32; 2] }
```

Passed to everything that takes a while.

## Watch::new

```rust
pub fn new(tell: impl Fn(Now) + Send + Sync + 'static, stop: Arc<AtomicBool>) -> Self
```

`tell` hears how far the work is, `stop` ends it.

## Watch::say

```rust
pub fn say(&self, line: &str, part: f32)
```

Tells the line and the part.

## Watch::within

```rust
pub fn within(&self, a: f32, b: f32) -> Self
```

A watch for one step of the work, whose progress counts only from `a` to `b` of the whole.

## Watch::check

```rust
pub fn check(&self) -> Result<(), String>
```

The reason why the work has to end now, if there is one.

## Watch::beside

```rust
pub fn beside(&self, takes: PathBuf) -> Beside
```

Looks twice a second whether a recording runs, for as long as the answer lives.

## Beside

```rust
pub struct Beside(Arc<AtomicBool>)
```

Ends that looking when it is dropped.
