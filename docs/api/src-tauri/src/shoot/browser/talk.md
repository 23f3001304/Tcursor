# src-tauri/src/shoot/browser/talk.rs

Questions and answers with one page of the browser.

## LONGEST

```rust
const LONGEST: Duration = Duration::from_secs(30);
```

How long an answer may take.

## Talk

```rust
pub struct Talk { wire: Wire, last: u64, pub door: Door }
```

The line, the number of the last question and the door.

## Talk::new

```rust
pub fn new(wire: Wire) -> Self
```

Begins to talk over a line.

## Talk::send

```rust
fn send(&mut self, method: &str, params: Value) -> Result<u64, String>
```

Sends a question and gives its number.

## Talk::hear

```rust
fn hear(&mut self, wait: Duration) -> Result<Option<Value>, String>
```

Takes one message. Events go to the door, answers are given back.

## Talk::ask

```rust
pub fn ask(&mut self, method: &str, params: Value) -> Result<Value, String>
```

Asks and waits for the answer.

## Talk::listen

```rust
pub fn listen(&mut self, long: Duration) -> Result<(), String>
```

Only listens for a while, so that events are heard.

## Talk::eval

```rust
pub fn eval(&mut self, script: &str) -> Result<Value, String>
```

Runs a line of script in the page and gives its value.
