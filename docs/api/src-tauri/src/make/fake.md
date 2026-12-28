# src-tauri/src/make/fake.rs

Stand-ins for the tests: a place with its own folders, and programs that take the same options and say the same lines as the real ones. The programs are this test program itself, started through small .cmd files.

## Place

```rust
pub struct Place(pub Bench, PathBuf)
```

The folders of one test, removed when it is dropped.

## Place::new

```rust
pub fn new(name: &str) -> Self
```

An empty place whose shelf the app can see.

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

## ball

```rust
pub fn ball(w: usize, h: usize, seed: u32) -> Pixels
```

A red ring on a light grey ground, what the fake painter answers.

## said

```rust
fn said(line: &str)
```

Writes to the output at once.

## options

```rust
fn options(args: &[String], pairs: &[&str], flags: &[&str]) -> Vec<(String, String)>
```

Reads the options and fails on one that the real program does not have.

## sd

```rust
fn sd(args: &[String])
```

The fake painter. The words FAIL, SLOW and NOMEM make it fail, wait, or run out of memory once.

## vision

```rust
fn vision(args: &[String])
```

The fake cutter. What it cuts out is blue, so that a test can tell it.

## triangle

```rust
pub fn triangle() -> Vec<u8>
```

The smallest GLB.

## trellis

```rust
fn trellis(args: &[String])
```

The fake sculptor. It wants a picture that is cut out.

## program

```rust
fn program()
```

What the .cmd files start. It is no test.
