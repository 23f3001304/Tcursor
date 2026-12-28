# src-tauri/src/make/online/google.rs

Pictures from Google, Nano Banana 3, through the Interactions API. Nothing is stored there on our wish.

## HOST

```rust
pub const HOST: &str = "https://generativelanguage.googleapis.com";
```

The address.

## MODEL

```rust
const MODEL: &str
```

The model.

## SINCE

```rust
pub const SINCE: &str = "2026-05-20";
```

The version of the API.

## SHAPES

```rust
const SHAPES: [(&str, f32); 10]
```

The shapes it can paint.

## SMALL

```rust
const SMALL: u32
```

Up to so many pixels the 1K size is asked for, above it 2K.

## Google

```rust
pub struct Google
```

The service with a key.

## Google::new

```rust
pub fn new(key: Secret) -> Self
```

With the real address.

## bad

```rust
pub fn bad(status: u16, body: &Value) -> Bad
```

Reads its errors.

## shape

```rust
pub(super) fn shape([w, h]: [u32; 2]) -> &'static str
```

The shape that is nearest to a size.
