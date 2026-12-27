# src-tauri/src/export/looks/solid/model/gltf/bytes.rs

The raw side of a glTF file.

## whole

```rust
pub fn whole(v: &Value) -> Option<usize>
```

A whole number that is not below zero.

## list

```rust
pub fn list(v: &Value) -> &[Value]
```

The values of a list, none when it is something else.

## File

```rust
pub struct File {
    pub json: Value,
    buffers: Vec<Vec<u8>>,
    left: Cell<usize>,
}
```

The text of a glTF file and the bytes that belong to it.

## unpacked

```rust
pub fn unpacked(s: &str) -> Option<Vec<u8>>
```

Bytes that were written as base64 text. None when something else is in it.

## fetched

```rust
pub fn fetched(uri: &str, more: More) -> Option<Vec<u8>>
```

What an address in the file stands for: bytes in the address itself, or a file next to it.

## File::open

```rust
pub fn open(bytes: &[u8], more: More) -> Result<File, String>
```

Reads the text and all bytes. The error is a sentence for the user.

## File::view

```rust
pub fn view(&self, i: usize) -> Option<&[u8]>
```

The bytes of a buffer view.

## File::numbers

```rust
pub fn numbers<const N: usize>(&self, i: usize) -> Result<Vec<[f32; N]>, String>
```

A list of numbers from the file, `N` of them together. Whole numbers that stand for parts of one are turned into them.

## File::counts

```rust
pub fn counts(&self, i: usize) -> Result<Vec<u32>, String>
```

Like `numbers`, but for counting: a number with decimals cannot hold a large one.
