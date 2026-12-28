# src-tauri/src/make/online/mod.rs

The services that make pictures and models with the user's own key.

## Which

```rust
pub enum Which
```

Google, OpenAI or Tripo.

## Which::ALL

```rust
pub const ALL: [Which; 3]
```

All three.

## Which::name

```rust
pub fn name(self) -> &'static str
```

Its name for people.

## Which::key

```rust
pub fn key(self) -> &'static str
```

The name its key is kept under.
