# src-tauri/src/shoot/eyes/local.rs

Talks to a model in llama.cpp on this computer. The questions are written the way the Holo models were taught.

## LONGEST

```rust
const LONGEST: Duration = Duration::from_secs(120);
```

How long an answer may take.

## NO_ANSWER

```rust
const NO_ANSWER: &str = "The eyes of TCursor did not answer.";
```

Said when none comes, or none that can be read.

## PLACES

```rust
const PLACES: f32 = 1000.0;
```

The model counts places from 0 to this.

## NOT_THERE

```rust
const NOT_THERE: &str = "If the target cannot be seen in the image, answer with x = 0 and y = 0.";
```

How the model says that a thing is not there.

## Local

```rust
pub struct Local { host: String }
```

Where the model listens. Always this computer.

## Local::at

```rust
pub fn at(port: u16) -> Self
```

The model behind a port of this computer.

## Local::ask

```rust
fn ask(&self, view: &View, text: &str, shape: Value) -> Result<Value, String>
```

Sends a picture with a question and reads the answer in the given shape.

## place

```rust
fn place() -> Value
```

The shape of an answer to "where".

## step_shape

```rust
fn step_shape() -> Value
```

The shape of an answer to "what now".

## told

```rust
fn told(ask: &Ask) -> String
```

The question "what now", with the names of what is there.

## next

```rust
fn next(said: &Value) -> Result<Next, String>
```

Reads the answer to it as one of our steps.

## Local::find

```rust
fn find(&mut self, view: &View, what: &str) -> Result<Option<[f32; 2]>, String>
```

Asks where something is.

## Local::next

```rust
fn next(&mut self, view: &View, ask: &Ask) -> Result<Next, String>
```

Asks what to do now.
