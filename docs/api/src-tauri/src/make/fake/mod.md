# src-tauri/src/make/fake/mod.rs

Stand-ins for the tests: a place with its own folders, and the entry of the programs in `programs.rs`. Each program is this test program itself, started through a small .cmd file.

## Place

```rust
pub struct Place(pub Bench, PathBuf);
```

The folders of one test, removed when it is dropped.

## Place::new

```rust
pub fn new(name: &str) -> Self
```

An empty place whose shelf and whose spoken files the app can see.

## Place::with

```rust
pub fn with(self, pack: &Pack) -> Self
```

Puts a whole pack there: weights of the right length without content, and the programs.

## sparse

```rust
fn sparse(file: &Path, bytes: u64)
```

A file of any length that takes no room.

## program

```rust
fn program()
```

What the .cmd files start. It is no test.
