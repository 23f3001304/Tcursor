# src-tauri/src/make/online/openai.rs

Pictures from OpenAI, GPT Image 2.6. With reference pictures it uses the way for changes, without them the one for new pictures.

## HOST

```rust
const HOST: &str
```

The address.

## MODEL

```rust
const MODEL: &str
```

The model.

## Openai

```rust
pub struct Openai
```

The service with a key.

## Openai::new

```rust
pub fn new(key: Secret) -> Self
```

With the real address.

## bad

```rust
fn bad(status: u16, body: &Value) -> Bad
```

Reads its errors.
