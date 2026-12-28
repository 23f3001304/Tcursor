# src-tauri/src/make/mark/glb.rs

The note in a GLB, in `asset.extras`.

## HEAD

```rust
const HEAD: usize
```

The length of its head.

## JSON

```rust
const JSON: &[u8]
```

The name of its first block.

## long

```rust
fn long(b: &[u8], at: usize) -> Option<usize>
```

A length in it.

## glb

```rust
pub fn glb(bytes: &[u8], by: &str) -> Option<Vec<u8>>
```

The same model with the note.
