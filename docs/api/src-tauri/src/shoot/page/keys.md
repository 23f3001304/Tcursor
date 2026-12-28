# src-tauri/src/shoot/page/keys.rs

Keys as the browser wants to be told about them.

## code

```rust
fn code(name: &str) -> i32
```

The number Windows has for a key.

## named

```rust
pub fn named(name: &str) -> [Value; 2]
```

Pressing and letting go of a key with a name.

## letter

```rust
pub fn letter(c: char) -> [Value; 2]
```

Pressing and letting go of the key that writes a letter.
