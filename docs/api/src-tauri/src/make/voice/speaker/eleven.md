# src-tauri/src/make/voice/speaker/eleven.rs

The voices of ElevenLabs, with a key of the user.

## Eleven

```rust
pub struct Eleven {
    pub(super) host: String,
    key: Secret,
}
```

The service.

## bad

```rust
fn bad(status: u16, body: &Value) -> Bad
```

What an answer that is a mistake means.

## Eleven::new

```rust
pub fn new(key: Secret) -> Self
```

With the key.

## Eleven::call

```rust
fn call(&self, path: &str, body: Body, w: &Watch) -> Result<Value, String>
```

One request.

## Eleven::one

```rust
fn one(&self, line: &str, o: &Order, w: &Watch) -> Result<Spoken, String>
```

One sentence, with the time of every letter of it. How it is said stands in brackets before the text.

## voice

```rust
fn voice(v: &Value) -> Option<Voice>
```

A voice of the account. A copy of somebody's voice is left out.
