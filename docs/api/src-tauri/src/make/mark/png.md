# src-tauri/src/make/mark/png.rs

The notes in a PNG: a text, and XMP with the IPTC digital source type.

## START

```rust
const START: &[u8]
```

The begin of every PNG.

## HEAD

```rust
const HEAD: usize
```

The length of its first block with what is before it.

## block

```rust
fn block(name: &[u8; 4], body: &[u8]) -> Vec<u8>
```

A block with its length and sum.

## escaped

```rust
fn escaped(s: &str) -> String
```

A text for XML.

## packet

```rust
fn packet(by: &str) -> String
```

The XMP.

## png

```rust
pub fn png(bytes: &[u8], by: &str) -> Option<Vec<u8>>
```

The same picture with both notes.
