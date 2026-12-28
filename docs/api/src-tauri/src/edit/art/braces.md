# src-tauri/src/edit/art/braces.rs

Texts of graphics may hold braces that are filled in for each moment, such as `{0>128}` or `{name}`. This is the one place that takes them apart.

## Bit

```rust
pub enum Bit<'a> {
    Plain(&'a str),
    Inside(&'a str),
}
```

Something that stands there as it is, or what stands between two braces, without the room around it.

## bits

```rust
pub fn bits(text: &str) -> Vec<Bit<'_>>
```

A text in its pieces. `{{` and `}}` are single braces that are meant as they are, for lines of code. A brace that never closes is left out.
