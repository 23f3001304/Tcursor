# src-tauri/src/make/online/send.rs

Sends a request and reads the answer, for all services. It can be stopped at any moment. A creation is sent again only when the service said that it did not begin.

## CONNECT

```rust
const CONNECT: Duration
```

The longest wait for a connection.

## SILENCE

```rust
const SILENCE: Duration
```

The longest wait for an answer.

## LOOK_UP

```rust
const LOOK_UP: Duration
```

How often it looks whether it must end.

## LONGEST_PAUSE

```rust
const LONGEST_PAUSE: Duration
```

The longest wait before another try.

## TRIES

```rust
const TRIES: u32
```

How often it tries.

## MOST_BYTES

```rust
const MOST_BYTES: u64
```

The largest answer.

## Body

```rust
pub enum Body
```

Nothing, JSON, or one PNG as a form sends it.

## Call

```rust
pub struct Call
```

One request.

## Bad

```rust
pub enum Bad
```

What can go wrong, the same for all services.

## Reads

```rust
pub type Reads
```

How a service's own error becomes one of these.

## words

```rust
pub fn words(of: Which, bad: Bad, said: &str) -> String
```

The error for people.

## Got

```rust
enum Got
```

What came back.

## once

```rust
fn once(c: &Call) -> Got
```

One request, blocking.

## beside

```rust
fn beside(c: &Call, w: &Watch) -> Result<Got, String>
```

The same on a thread, so that a stop works at once.

## said

```rust
pub fn said(body: &Value) -> &str
```

The words of the service in an error.

## send

```rust
pub fn send(of: Which, c: &Call, bad: Reads, w: &Watch) -> Result<Vec<u8>, String>
```

Sends it, waits when the service is busy, and gives the bytes.

## json

```rust
pub fn json(of: Which, c: &Call, bad: Reads, w: &Watch) -> Result<Value, String>
```

The same for an answer in JSON.

## unpacked

```rust
pub fn unpacked(of: Which, base64: Option<&str>) -> Result<Vec<u8>, String>
```

Bytes from base64.

## packed

```rust
pub fn packed(bytes: &[u8]) -> String
```

Bytes as base64.
