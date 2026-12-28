# src-tauri/src/process/fake_http.rs

A small server on this computer for tests.

## Asked

```rust
pub struct Asked
```

A request: its head and its body.

## Asked::header

```rust
pub fn header(&self, name: &str) -> Option<String>
```

A header by its name.

## Asked::json

```rust
pub fn json(&self) -> serde_json::Value
```

The body as JSON.

## Answer

```rust
pub struct Answer
```

A status, more headers and a body, which can break off.

## Answer::new

```rust
pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self
```

A plain answer.

## Fake

```rust
pub struct Fake
```

The server and what it was asked.

## request

```rust
fn request(s: &TcpStream) -> Option<Asked>
```

Reads one request.

## Fake::new

```rust
pub fn new(say: impl Fn(usize, &Asked) -> Answer + Send + 'static) -> Self
```

Answers with a function that gets the number of the request and the request.

## Fake::files

```rust
pub fn files(files: Vec<(&'static str, Vec<u8>)>, cut: Option<usize>) -> Self
```

Serves files, also from the middle on.

## Fake::asked

```rust
pub fn asked(&self) -> Vec<Asked>
```

The requests so far.
