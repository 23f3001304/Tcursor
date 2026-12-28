# src-tauri/src/make/voice/speaker/google.rs

The voices of Google, with a key of the user.

## Google

```rust
pub struct Google {
    pub(super) host: String,
    key: Secret,
}
```

The service.

## Google::new

```rust
pub fn new(key: Secret) -> Self
```

With the key.

## Google::one

```rust
fn one(&self, line: &str, o: &Order, w: &Watch) -> Result<Vec<u8>, String>
```

One sentence. How it is said goes beside the text, and nothing is kept over there.
