# src-tauri/src/shoot/run/watch.rs

How somebody follows a demo while it is made, and ends it.

## STOPPED

```rust
pub const STOPPED: &str = "Stopped.";
```

Said when it was ended by the person.

## Now

```rust
pub struct Now { pub line: String, pub part: f32 }
```

What is being done and how much is done.

## Watch

```rust
pub struct Watch { tell: Arc<dyn Fn(Now) + Send + Sync>, stop: Arc<AtomicBool>, span: [f32; 2] }
```

Tells about the work and looks whether it should end.

## Watch::default

```rust
fn default() -> Self
```

Tells nobody and never ends.

## Watch::new

```rust
pub fn new(tell: impl Fn(Now) + Send + Sync + 'static, stop: Arc<AtomicBool>) -> Self
```

Tells through a function and ends with a switch.

## Watch::say

```rust
pub fn say(&self, line: &str, part: f32)
```

Tells what is being done.

## Watch::within

```rust
pub fn within(&self, a: f32, b: f32) -> Self
```

For one part of the work.

## Watch::check

```rust
pub fn check(&self) -> Result<(), String>
```

An error when the work should end.
