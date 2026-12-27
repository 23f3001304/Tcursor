# src-tauri/src/ai/director/drive/claude/fake_server.rs

A small fake of the Claude service on localhost for the tests: it answers each request with the next scripted reply and remembers what it was asked.

## Say

```rust
pub enum Say { Json(u16, &'static str, Value), Stream(Vec<Value>), Hang(Vec<Value>) }
```

One scripted answer: a status with extra header lines and a body, a stream of events, or a stream that stays open until the client leaves.

## Asked

```rust
pub struct Asked { pub head: String, pub body: Value }
```

One received request. `head` is lower case.

## Fake

```rust
pub struct Fake { pub host: String, asked: Arc<Mutex<Vec<Asked>>> }
```

The running fake and its address.

## request

```rust
fn request(s: &TcpStream) -> Option<Asked>
```

Reads one HTTP request with a JSON body.

## stream

```rust
fn stream(s: &mut TcpStream, events: &[Value])
```

Writes the events as server sent events.

## answer

```rust
fn answer(s: TcpStream, say: &Say)
```

Writes one scripted answer.

## Fake::new

```rust
pub fn new(answers: Vec<Say>) -> Self
```

Listens on a free port and gives the answers in turn, one for each request.

## Fake::asked

```rust
pub fn asked(&self) -> Vec<Asked>
```

The requests so far.

## block

```rust
fn block(i: usize, b: &Value) -> Vec<Value>
```

The stream events of one content block. A tool's input is sent in parts, so the client has to join them.

## events

```rust
pub fn events(stop: &str, blocks: &[Value]) -> Vec<Value>
```

The events of one whole answer with this stop reason.

## call

```rust
pub fn call(id: &str, name: &str, input: Value) -> Value
```

A `tool_use` block.
