# src-tauri/src/shoot/browser/wire.rs

The line to the browser: a small web socket for text messages, only to this computer.

## Wire

```rust
pub struct Wire { to: TcpStream, came: Vec<u8>, text: Vec<u8>, sent: u32 }
```

The connection, and the bytes of messages that are not complete yet.

## GONE

```rust
const GONE: &str = "The browser went away.";
```

Said when the browser ended.

## ANSWER

```rust
const ANSWER: Duration = Duration::from_secs(10);
```

How long the first handshake may take.

## LARGEST

```rust
const LARGEST: usize = 256 << 20;
```

The largest message that is taken, in bytes.

## lost

```rust
fn lost(e: impl std::fmt::Display) -> String
```

Notes the exact error and gives the plain one.

## Wire::open

```rust
pub fn open(port: u16, path: &str) -> Result<Self, String>
```

Connects and shakes hands.

## Wire::send

```rust
fn send(&mut self, kind: u8, body: &[u8]) -> Result<(), String>
```

Sends one message of a kind.

## Wire::say

```rust
pub fn say(&mut self, text: &str) -> Result<(), String>
```

Sends a text.

## Wire::piece

```rust
fn piece(&mut self) -> Result<Option<(bool, u8, Vec<u8>)>, String>
```

Takes one complete piece of a message out of the bytes that came.

## Wire::hear

```rust
pub fn hear(&mut self, wait: Duration) -> Result<Option<String>, String>
```

The next text, or `None` when none comes in time. Answers pings and puts pieces together.
