# src-tauri/src/make/watch.rs

How somebody follows a job and ends it.

## STOPPED

```rust
pub const STOPPED: &str
```

The error of a job the user ended. The window shows nothing for it.

## RECORDING

```rust
pub const RECORDING: &str
```

The error when a take runs or begins.

## LOOK_EVERY

```rust
const LOOK_EVERY: Duration
```

How often it looks for a take.

## LOOK_UP

```rust
const LOOK_UP: Duration
```

How often a pause looks up whether it must end.

## Now

```rust
pub struct Now
```

A line and how much of all of it is done.

## Tell

```rust
type Tell
```

Who hears it.

## Watch

```rust
pub struct Watch
```

The line to the one who follows, the flag that stops, and which part of the whole this is.

## Watch::new

```rust
pub fn new(tell: impl Fn(Now) + Send + Sync + 'static, stop: Arc<AtomicBool>) -> Self
```

With somebody who hears it and a flag that stops it. `default` has neither.

## Watch::say

```rust
pub fn say(&self, line: &str, part: f32)
```

Tells how far it is, from 0 to 1 of this part.

## Watch::within

```rust
pub fn within(&self, a: f32, b: f32) -> Self
```

The same watch for one part of the work.

## Watch::check

```rust
pub fn check(&self) -> Result<(), String>
```

`Err` when the work must end now, with the reason in plain words.

## Watch::beside

```rust
pub fn beside(&self, takes: PathBuf) -> Beside
```

Looks for a running take, also one of another TCursor, until the answer is dropped.

## Watch::rest

```rust
pub fn rest(&self, long: Duration) -> Result<(), String>
```

Waits, but ends at once when the work must end.

## Beside

```rust
pub struct Beside(Arc<AtomicBool>)
```

Ends the looking when it is dropped.
